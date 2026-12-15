//! Motor multimedia local, independiente de la interfaz y sin crates externos.
use std::{
    ffi::{OsStr, OsString},
    fs,
    io::{BufRead, BufReader, Read},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub type Result<T> = std::result::Result<T, String>;
#[derive(Clone, Debug)]
pub struct MediaInfo {
    pub bytes: u64,
    pub duration: f64,
    pub width: u32,
    pub height: u32,
    pub audio: bool,
}
#[derive(Clone, Debug)]
pub struct Tools {
    pub ffmpeg: PathBuf,
    pub ffprobe: PathBuf,
}
#[derive(Clone, Copy, Debug)]
pub enum Operation {
    Compress(u32),
    Split(u32),
}
#[derive(Clone, Debug)]
pub struct Artifact {
    pub path: PathBuf,
    pub info: MediaInfo,
}
#[derive(Clone, Debug)]
pub struct JobResult {
    pub folder: PathBuf,
    pub files: Vec<Artifact>,
    pub original_bytes: u64,
    pub warning: Option<String>,
}
impl JobResult {
    pub fn bytes(&self) -> u64 {
        self.files.iter().map(|a| a.info.bytes).sum()
    }
    pub fn summary(&self) -> String {
        let mut s = format!(
            "{} archivo(s) · {} → {}",
            self.files.len(),
            human_size(self.original_bytes),
            human_size(self.bytes())
        );
        if self.files.len() == 1 {
            s.push_str(&format!(
                " · reducción {:.1}%",
                100.0 * (1.0 - self.bytes() as f64 / self.original_bytes as f64)
            ));
        } else {
            s.push_str("\nDuración de partes: ");
            s.push_str(
                &self
                    .files
                    .iter()
                    .map(|a| format_duration(a.info.duration))
                    .collect::<Vec<_>>()
                    .join(" / "),
            );
        }
        if let Some(w) = &self.warning {
            s.push_str("\n");
            s.push_str(w);
        }
        s.push_str("\n");
        s.push_str(&self.folder.to_string_lossy());
        s
    }
}
#[derive(Clone, Debug)]
pub struct Progress {
    pub fraction: f64,
    pub phase: &'static str,
}
pub type Cancel = Arc<AtomicBool>;
pub fn new_cancel() -> Cancel {
    Arc::new(AtomicBool::new(false))
}
fn canceled(cancel: &Cancel) -> Result<()> {
    if cancel.load(Ordering::Relaxed) {
        Err("Operación cancelada.".into())
    } else {
        Ok(())
    }
}
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

pub fn human_size(n: u64) -> String {
    if n >= 1_000_000_000 {
        format!("{:.2} GB", n as f64 / 1e9)
    } else if n >= 1_000_000 {
        format!("{:.1} MB", n as f64 / 1e6)
    } else if n >= 1000 {
        format!("{:.1} KB", n as f64 / 1000.)
    } else {
        format!("{n} B")
    }
}
pub fn format_duration(d: f64) -> String {
    let t = d.max(0.).round() as u64;
    format!("{:02}:{:02}:{:02}", t / 3600, t % 3600 / 60, t % 60)
}
pub fn target_bytes(bytes: u64, percent: u32) -> Result<u64> {
    if ![30, 52, 75].contains(&percent) || bytes == 0 {
        return Err("Nivel de compresión inválido.".into());
    }
    Ok(((bytes as u128 * (100 - percent) as u128) / 100) as u64)
}
pub fn bitrate_plan(bytes: u64, duration: f64, percent: u32, audio: bool) -> Result<(u64, u64)> {
    if !duration.is_finite() || duration <= 0. {
        return Err("Duración inválida.".into());
    }
    let total = (target_bytes(bytes, percent)? as f64 * 8. / duration * 0.97) as u64;
    let a = if !audio {
        0
    } else if total >= 128_000 + 100_000 {
        128_000
    } else {
        64_000
    };
    let v = total.saturating_sub(a);
    if v < 50_000 {
        return Err("El tamaño objetivo es demasiado pequeño para conservar un video útil. Prueba una reducción menor.".into());
    }
    Ok((v, a))
}
pub fn split_times(duration: f64, parts: u32) -> Result<String> {
    if !duration.is_finite() || duration <= 0. || !(2..=5).contains(&parts) {
        return Err("Selecciona entre 2 y 5 partes y un video con duración válida.".into());
    }
    Ok((1..parts)
        .map(|i| format!("{:.6}", duration * i as f64 / parts as f64))
        .collect::<Vec<_>>()
        .join(","))
}
fn cmd(program: &Path) -> Command {
    let mut c = Command::new(program);
    c.stdin(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x08000000);
    }
    c
}
fn find_tool(name: &str) -> Result<PathBuf> {
    let exe = if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_owned()
    };
    let mut candidates = Vec::new();
    if let Some(paths) = std::env::var_os("PATH") {
        for p in std::env::split_paths(&paths) {
            if !p.as_os_str().is_empty() {
                candidates.push(p.join(&exe))
            }
        }
    }
    if let Ok(p) = std::env::current_exe() {
        if let Some(dir) = p.parent() {
            candidates.push(dir.join(&exe));
        }
    }
    candidates.into_iter().find(|p| p.is_file()).ok_or_else(|| {
        format!(
            "No se encontró {exe}. Instala FFmpeg o coloca ffmpeg y ffprobe junto a Video Ligero."
        )
    })
}
impl Tools {
    pub fn discover() -> Result<Self> {
        Ok(Self {
            ffmpeg: find_tool("ffmpeg")?,
            ffprobe: find_tool("ffprobe")?,
        })
    }
}
fn allowed_ext(path: &Path) -> Result<String> {
    let ext = path
        .extension()
        .and_then(OsStr::to_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    if ["mp4", "mov", "mkv", "avi"].contains(&ext.as_str()) {
        Ok(ext)
    } else {
        Err("Formato no admitido. Selecciona MP4, MOV, MKV o AVI.".into())
    }
}
fn valid_path(path: &Path) -> Result<PathBuf> {
    allowed_ext(path)?;
    let p = fs::canonicalize(path).map_err(err)?;
    let m = fs::metadata(&p).map_err(err)?;
    if !m.is_file() || m.len() == 0 {
        return Err("El archivo está vacío o no es un video válido.".into());
    }
    Ok(p)
}

struct ChildGuard(Child);
impl Drop for ChildGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
fn capture(mut c: Command, cancel: &Cancel, limit: usize, timeout: Duration) -> Result<String> {
    canceled(cancel)?;
    let mut child = ChildGuard(
        c.stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(err)?,
    );
    let stdout = child.0.stdout.take().ok_or("No se pudo leer FFprobe.")?;
    let stderr = child
        .0
        .stderr
        .take()
        .ok_or("No se pudo leer diagnóstico.")?;
    let a = thread::spawn(move || read_capped(stdout, limit));
    let b = thread::spawn(move || read_tail(stderr, 12000));
    let start = Instant::now();
    let mut interrupted = None;
    let status = loop {
        if cancel.load(Ordering::Relaxed) || start.elapsed() > timeout {
            interrupted = Some(if cancel.load(Ordering::Relaxed) {
                "Operación cancelada."
            } else {
                "FFprobe no respondió a tiempo."
            });
            let _ = child.0.kill();
            break child.0.wait().map_err(err)?;
        }
        if let Some(s) = child.0.try_wait().map_err(err)? {
            break s;
        }
        thread::sleep(Duration::from_millis(20));
    };
    let out = a.join().map_err(|_| "Error leyendo metadatos.")??;
    let detail = b.join().unwrap_or_default();
    if let Some(e) = interrupted {
        return Err(e.into());
    }
    if !status.success() {
        return Err(format!("No se pudo leer el video: {}", detail.trim()));
    }
    Ok(String::from_utf8_lossy(&out).into_owned())
}
fn read_capped(mut r: impl Read, limit: usize) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut buf = [0u8; 8192];
    let mut overflow = false;
    loop {
        let n = r.read(&mut buf).map_err(err)?;
        if n == 0 {
            break;
        }
        if out.len() + n > limit {
            overflow = true
        } else {
            out.extend_from_slice(&buf[..n]);
        }
    }
    if overflow {
        Err("La salida de metadatos excedió el límite.".into())
    } else {
        Ok(out)
    }
}
fn read_tail(mut r: impl Read, limit: usize) -> String {
    let mut out = Vec::new();
    let mut buf = [0u8; 4096];
    while let Ok(n) = r.read(&mut buf) {
        if n == 0 {
            break;
        }
        out.extend_from_slice(&buf[..n]);
        if out.len() > limit {
            out.drain(..out.len() - limit);
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}
fn probe_cmd(tools: &Tools, path: &Path) -> Command {
    let mut c = cmd(&tools.ffprobe);
    c.args([
        "-v",
        "error",
        "-protocol_whitelist",
        "file,pipe",
        "-format_whitelist",
        "mov,matroska,avi",
    ]);
    c.arg("-i").arg(path);
    c
}
pub fn probe(tools: &Tools, path: &Path, cancel: &Cancel) -> Result<MediaInfo> {
    let path = valid_path(path)?;
    let bytes = fs::metadata(&path).map_err(err)?.len();
    let mut c = probe_cmd(tools, &path);
    c.args([
        "-select_streams",
        "V:0",
        "-show_entries",
        "stream=width,height,duration:format=duration",
        "-of",
        "default",
    ]);
    let text = capture(c, cancel, 65536, Duration::from_secs(90))?;
    let (mut w, mut h, mut sd, mut fd, mut section) = (0, 0, 0., 0., "");
    for l in text.lines() {
        if l.starts_with('[') {
            section = l;
        } else if let Some((k, v)) = l.split_once('=') {
            match k {
                "width" => w = v.parse().unwrap_or(0),
                "height" => h = v.parse().unwrap_or(0),
                "duration" => {
                    let d = v.parse::<f64>().unwrap_or(0.);
                    if section == "[FORMAT]" {
                        fd = d
                    } else if section == "[STREAM]" {
                        sd = d
                    }
                }
                _ => {}
            }
        }
    }
    let d = if fd > 0. && fd.is_finite() { fd } else { sd };
    if w == 0 || h == 0 || !d.is_finite() || d <= 0. {
        return Err("No se encontró una pista de video válida con duración conocida.".into());
    }
    let mut c = probe_cmd(tools, &path);
    c.args([
        "-select_streams",
        "a:0",
        "-show_entries",
        "stream=index",
        "-of",
        "csv=p=0",
    ]);
    let audio = !capture(c, cancel, 4096, Duration::from_secs(90))?
        .trim()
        .is_empty();
    Ok(MediaInfo {
        bytes,
        duration: d,
        width: w,
        height: h,
        audio,
    })
}

fn run_ffmpeg(
    mut c: Command,
    cancel: &Cancel,
    duration: f64,
    base: f64,
    span: f64,
    phase: &'static str,
    notify: &mut impl FnMut(Progress),
) -> Result<()> {
    canceled(cancel)?;
    notify(Progress {
        fraction: base,
        phase,
    });
    let mut child = ChildGuard(
        c.stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(err)?,
    );
    let stdout = child
        .0
        .stdout
        .take()
        .ok_or("No se pudo obtener progreso.")?;
    let stderr = child
        .0
        .stderr
        .take()
        .ok_or("No se pudo obtener diagnóstico.")?;
    let (tx, rx) = mpsc::channel();
    let reader = thread::spawn(move || {
        for l in BufReader::new(stdout)
            .lines()
            .map_while(std::result::Result::ok)
        {
            if let Some(v) = l.strip_prefix("out_time_us=") {
                if let Ok(us) = v.parse::<f64>() {
                    let _ = tx.send(us / 1e6);
                }
            }
        }
    });
    let logger = thread::spawn(move || read_tail(stderr, 16000));
    let mut last = base;
    let mut was_canceled = false;
    let status = loop {
        if cancel.load(Ordering::Relaxed) {
            was_canceled = true;
            let _ = child.0.kill();
            break child.0.wait().map_err(err)?;
        }
        if let Some(s) = child.0.try_wait().map_err(err)? {
            break s;
        }
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(t) => {
                let p = base + span * (t / duration).clamp(0., 0.995);
                if p >= last {
                    last = p;
                    notify(Progress { fraction: p, phase });
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => thread::sleep(Duration::from_millis(30)),
            _ => {}
        }
    };
    let _ = reader.join();
    let log = logger.join().unwrap_or_default();
    if was_canceled {
        return Err("Operación cancelada.".into());
    }
    if !status.success() {
        return Err(format!(
            "FFmpeg no pudo completar el trabajo.\n{}",
            log.trim()
        ));
    }
    canceled(cancel)?;
    notify(Progress {
        fraction: base + span,
        phase,
    });
    Ok(())
}
fn ffmpeg_cmd(tools: &Tools, input: &Path) -> Command {
    let mut c = cmd(&tools.ffmpeg);
    c.args([
        "-hide_banner",
        "-loglevel",
        "error",
        "-nostdin",
        "-n",
        "-progress",
        "pipe:1",
        "-nostats",
        "-protocol_whitelist",
        "file,pipe",
        "-format_whitelist",
        "mov,matroska,avi",
        "-i",
    ])
    .arg(input);
    c
}
static SEQ: AtomicU64 = AtomicU64::new(0);
struct TempDir(PathBuf);
impl TempDir {
    fn create(dir: &Path) -> Result<Self> {
        for _ in 0..100 {
            let n = SEQ.fetch_add(1, Ordering::Relaxed);
            let t = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let p = dir.join(format!(".video-ligero-{}-{t}-{n}", std::process::id()));
            match fs::create_dir(&p) {
                Ok(()) => return Ok(Self(p)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(err(e)),
            }
        }
        Err("No se pudo crear carpeta temporal.".into())
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn available_space(dir: &Path) -> Result<u64> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetDiskFreeSpaceExW(
                path: *const u16,
                available: *mut u64,
                total: *mut u64,
                free: *mut u64,
            ) -> i32;
        }
        let wide: Vec<u16> = dir.as_os_str().encode_wide().chain(Some(0)).collect();
        let mut available = 0;
        if unsafe {
            GetDiskFreeSpaceExW(
                wide.as_ptr(),
                &mut available,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        } == 0
        {
            return Err("No se pudo comprobar el espacio disponible.".into());
        }
        Ok(available)
    }
    #[cfg(not(windows))]
    {
        let o = Command::new("df")
            .args(["-Pk", "--"])
            .arg(dir)
            .env("LC_ALL", "C")
            .output()
            .map_err(err)?;
        if !o.status.success() {
            return Err("No se pudo comprobar el espacio disponible.".into());
        }
        String::from_utf8_lossy(&o.stdout)
            .lines()
            .last()
            .and_then(|l| l.split_whitespace().nth(3))
            .and_then(|v| v.parse::<u64>().ok())
            .map(|v| v.saturating_mul(1024))
            .ok_or("No se pudo interpretar el espacio disponible.".into())
    }
}
fn publish(
    dir: &Path,
    stem: &OsStr,
    label: &str,
    files: Vec<Artifact>,
    cancel: &Cancel,
) -> Result<(PathBuf, Vec<Artifact>)> {
    canceled(cancel)?;
    // Crear un directorio exclusivo evita pisar cualquier resultado previo, incluso en ejecuciones simultáneas.
    let folder = (1..10000)
        .find_map(|i| {
            let mut name = OsString::from(stem);
            name.push(format!(" - {label}"));
            if i > 1 {
                name.push(format!(" ({i})"));
            }
            let path = dir.join(name);
            match fs::create_dir(&path) {
                Ok(()) => Some(Ok(path)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => None,
                Err(e) => Some(Err(err(e))),
            }
        })
        .ok_or("No se encontró un nombre de salida libre.")??;
    let mut final_files: Vec<Artifact> = Vec::new();
    for artifact in files {
        let dest = folder.join(
            artifact
                .path
                .file_name()
                .unwrap_or_else(|| OsStr::new("video.mp4")),
        );
        let r = canceled(cancel).and_then(|_| {
            if dest.exists() {
                return Err("El destino ya existe.".into());
            }
            fs::rename(&artifact.path, &dest).map_err(err)
        });
        if let Err(e) = r {
            for f in &final_files {
                let _ = fs::remove_file(&f.path);
            }
            let _ = fs::remove_dir(&folder);
            return Err(e);
        }
        final_files.push(Artifact {
            path: dest,
            info: artifact.info,
        });
    }
    Ok((folder, final_files))
}

pub fn execute(
    tools: &Tools,
    input: &Path,
    output: &Path,
    operation: Operation,
    cancel: &Cancel,
    mut notify: impl FnMut(Progress),
) -> Result<JobResult> {
    let ext = allowed_ext(input)?;
    let input = valid_path(input)?;
    let output =
        fs::canonicalize(output).map_err(|e| format!("Carpeta de destino inválida: {e}"))?;
    if !output.is_dir() {
        return Err("Selecciona una carpeta de destino válida.".into());
    }
    notify(Progress {
        fraction: 0.,
        phase: "Analizando video",
    });
    let info = probe(tools, &input, cancel)?;
    let required = match operation {
        Operation::Compress(p) => target_bytes(info.bytes, p)?,
        Operation::Split(n) => {
            split_times(info.duration, n)?;
            info.bytes
        }
    };
    let need = required.saturating_add((required / 10).max(16_000_000));
    if available_space(&output)? < need {
        return Err(format!(
            "Espacio insuficiente. Se requieren aproximadamente {} libres.",
            human_size(need)
        ));
    }
    let temp = TempDir::create(&output)?;
    let stem = input.file_stem().unwrap_or_else(|| OsStr::new("video"));
    let (files, label, warning) = match operation {
        Operation::Compress(percent) => {
            let (v, a) = bitrate_plan(info.bytes, info.duration, percent, info.audio)?;
            let passlog = temp.0.join("stats");
            let target = temp.0.join("video.mp4");
            for pass in [1, 2] {
                let mut c = ffmpeg_cmd(tools, &input);
                c.args([
                    "-map",
                    "0:V:0",
                    "-c:v",
                    "libx264",
                    "-preset",
                    "fast",
                    "-pix_fmt",
                    "yuv420p",
                    "-vf",
                    "scale=trunc(iw/2)*2:trunc(ih/2)*2",
                    "-b:v",
                ])
                .arg(v.to_string())
                .args(["-pass", if pass == 1 { "1" } else { "2" }, "-passlogfile"])
                .arg(&passlog);
                if pass == 1 {
                    c.args(["-an", "-f", "null", "-"]);
                } else {
                    c.args(["-map", "0:a:0?"]);
                    if a > 0 {
                        c.args(["-c:a", "aac", "-b:a"]).arg(a.to_string());
                    }
                    c.args(["-movflags", "+faststart"]).arg(&target);
                }
                let (base, span, phase) = if pass == 1 {
                    (0.0, 0.45, "Compresión · pasada 1 de 2")
                } else {
                    (0.45, 0.53, "Compresión · pasada 2 de 2")
                };
                run_ffmpeg(c, cancel, info.duration, base, span, phase, &mut notify)?;
            }
            let result = probe(tools, &target, cancel)?;
            if result.bytes >= info.bytes {
                return Err("No se consiguió reducir el tamaño de este video. El original permanece intacto.".into());
            }
            if (result.duration - info.duration).abs() > 1.0_f64.max(info.duration * 0.02) {
                return Err(
                    "La duración final difiere de la original; se descartó el resultado.".into(),
                );
            }
            let actual = 100. * (1. - result.bytes as f64 / info.bytes as f64);
            let (min, max) = match percent {
                30 => (25., 35.),
                52 => (50., 55.),
                _ => (70., 80.),
            };
            let warning = if actual < min || actual > max {
                Some(format!(
                    "Reducción real fuera del rango orientativo ({min:.0}–{max:.0}%)."
                ))
            } else {
                None
            };
            let mut name = stem.to_os_string();
            name.push(format!("_reducido_{percent}.mp4"));
            let named = temp.0.join(name);
            fs::rename(&target, &named).map_err(err)?;
            (
                vec![Artifact {
                    path: named,
                    info: result,
                }],
                format!("reducción {percent}%"),
                warning,
            )
        }
        Operation::Split(parts) => {
            let times = split_times(info.duration, parts)?;
            let pattern = format!("part-%03d.{ext}");
            let mut c = ffmpeg_cmd(tools, &input);
            c.current_dir(&temp.0);
            c.args([
                "-map",
                "0:V:0",
                "-map",
                "0:a:0?",
                "-c",
                "copy",
                "-f",
                "segment",
                "-segment_times",
                &times,
                "-reset_timestamps",
                "1",
                "-segment_start_number",
                "1",
            ])
            .arg(&pattern);
            run_ffmpeg(
                c,
                cancel,
                info.duration,
                0.,
                0.95,
                "Dividiendo sin recodificar",
                &mut notify,
            )?;
            let mut paths = fs::read_dir(&temp.0)
                .map_err(err)?
                .collect::<std::io::Result<Vec<_>>>()
                .map_err(err)?
                .into_iter()
                .map(|e| e.path())
                .filter(|p| p.extension().and_then(OsStr::to_str) == Some(&ext))
                .collect::<Vec<_>>();
            paths.sort();
            if paths.len() != parts as usize {
                return Err(format!(
                    "El video contiene pocos fotogramas clave: se obtuvieron {} de {parts} partes. Prueba menos partes; no se guardaron segmentos parciales.",
                    paths.len()
                ));
            }
            let mut files = Vec::new();
            let ideal = info.duration / parts as f64;
            let mut uneven = false;
            for (i, p) in paths.into_iter().enumerate() {
                canceled(cancel)?;
                let m = probe(tools, &p, cancel)?;
                if (m.duration - ideal).abs() > ideal * 0.05 {
                    uneven = true;
                }
                let mut name = stem.to_os_string();
                name.push(format!("_parte_{:02}_de_{parts:02}.{ext}", i + 1));
                let dest = temp.0.join(name);
                fs::rename(p, &dest).map_err(err)?;
                files.push(Artifact {
                    path: dest,
                    info: m,
                });
            }
            let warning = if uneven {
                Some("Las duraciones difieren del objetivo por los fotogramas clave del video (sin pérdida por recodificación).".into())
            } else {
                None
            };
            (files, format!("{parts} partes"), warning)
        }
    };
    notify(Progress {
        fraction: 0.99,
        phase: "Guardando resultados",
    });
    let (folder, files) = publish(&output, stem, &label, files, cancel)?;
    notify(Progress {
        fraction: 1.,
        phase: "Completado",
    });
    Ok(JobResult {
        folder,
        files,
        original_bytes: info.bytes,
        warning,
    })
}
