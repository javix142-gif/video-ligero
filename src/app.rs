use std::{
    path::PathBuf,
    sync::{atomic::Ordering, mpsc},
    thread,
};
use video_ligero::{self as media, Cancel, JobResult, MediaInfo, Operation, Progress, Tools};

enum Message {
    Probe(media::Result<MediaInfo>),
    Progress(Progress),
    Finished(media::Result<JobResult>),
}
pub struct App {
    pub input: Option<PathBuf>,
    pub output: Option<PathBuf>,
    pub info: Option<MediaInfo>,
    pub mode: usize,
    pub level: usize,
    pub parts: usize,
    pub busy: bool,
    pub progress: f64,
    pub status: String,
    pub result: Option<JobResult>,
    pub closing: bool,
    cancel: Option<Cancel>,
    rx: Option<mpsc::Receiver<Message>>,
}
impl Default for App {
    fn default() -> Self {
        Self {
            input: None,
            output: None,
            info: None,
            mode: 0,
            level: 1,
            parts: 0,
            busy: false,
            progress: 0.,
            status: "Selecciona un video para comenzar.".into(),
            result: None,
            closing: false,
            cancel: None,
            rx: None,
        }
    }
}
impl App {
    pub fn can_start(&self) -> bool {
        !self.busy && self.info.is_some() && self.output.is_some() && self.input.is_some()
    }
    pub fn select(&mut self, path: PathBuf) {
        if self.busy {
            return;
        }
        let path = std::fs::canonicalize(&path).unwrap_or(path);
        self.info = None;
        self.result = None;
        self.progress = 0.;
        self.status = "Leyendo información del video…".into();
        self.output = path.parent().map(|p| p.to_path_buf());
        self.input = Some(path.clone());
        self.busy = true;
        let cancel = media::new_cancel();
        self.cancel = Some(cancel.clone());
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        thread::spawn(move || {
            let r = Tools::discover().and_then(|t| media::probe(&t, &path, &cancel));
            let _ = tx.send(Message::Probe(r));
        });
    }
    pub fn operation(&self) -> Operation {
        if self.mode == 0 {
            Operation::Compress([30, 52, 75][self.level.min(2)])
        } else {
            Operation::Split((self.parts.min(3) + 2) as u32)
        }
    }
    pub fn start(&mut self) {
        if !self.can_start() {
            return;
        }
        let input = self.input.clone().unwrap();
        let output = self.output.clone().unwrap();
        let op = self.operation();
        self.busy = true;
        self.progress = 0.;
        self.result = None;
        self.status = "Preparando procesamiento…".into();
        let cancel = media::new_cancel();
        self.cancel = Some(cancel.clone());
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        thread::spawn(move || {
            let r = Tools::discover().and_then(|tools| {
                media::execute(&tools, &input, &output, op, &cancel, |p| {
                    let _ = tx.send(Message::Progress(p));
                })
            });
            let _ = tx.send(Message::Finished(r));
        });
    }
    pub fn cancel(&mut self) {
        if let Some(c) = &self.cancel {
            c.store(true, Ordering::Relaxed);
            self.status = "Cancelando…".into();
        }
    }
    pub fn poll(&mut self) -> bool {
        let mut changed = false;
        let mut done = false;
        if let Some(rx) = &self.rx {
            loop {
                match rx.try_recv() {
                    Ok(Message::Probe(r)) => {
                        changed = true;
                        done = true;
                        match r {
                            Ok(i) => {
                                self.info = Some(i);
                                self.status =
                                    "Video listo. Elige una operación y presiona Iniciar.".into();
                            }
                            Err(e) => self.status = e,
                        }
                    }
                    Ok(Message::Progress(p)) => {
                        changed = true;
                        self.progress = self.progress.max(p.fraction);
                        if !self
                            .cancel
                            .as_ref()
                            .is_some_and(|c| c.load(Ordering::Relaxed))
                        {
                            self.status = p.phase.into();
                        }
                    }
                    Ok(Message::Finished(r)) => {
                        changed = true;
                        done = true;
                        match r {
                            Ok(r) => {
                                self.progress = 1.;
                                self.status = r.summary();
                                self.result = Some(r);
                            }
                            Err(e) => {
                                self.progress = 0.;
                                self.status = e
                            }
                        }
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        if !done {
                            self.status = "El procesamiento terminó inesperadamente.".into();
                            self.progress = 0.;
                            changed = true;
                            done = true;
                        }
                        break;
                    }
                }
            }
        }
        if done {
            self.busy = false;
            self.cancel = None;
            self.rx = None;
        }
        changed
    }
    pub fn file_label(&self) -> String {
        self.input
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or("Ningún video seleccionado".into())
    }
    pub fn metadata(&self) -> String {
        self.info
            .as_ref()
            .map(|i| {
                format!(
                    "{}   ·   {} × {}   ·   {}{}",
                    media::human_size(i.bytes),
                    i.width,
                    i.height,
                    media::format_duration(i.duration),
                    if i.audio { "" } else { "   ·   sin audio" }
                )
            })
            .unwrap_or("MP4, MOV, MKV y AVI · procesamiento local".into())
    }
    pub fn destination(&self) -> String {
        self.output
            .as_ref()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or("Carpeta del video (por defecto)".into())
    }
    pub fn estimate(&self) -> String {
        match (self.operation(), &self.info) {
            (Operation::Compress(p), Some(i)) => format!(
                "Tamaño objetivo: {} (aprox.)",
                media::human_size(media::target_bytes(i.bytes, p).unwrap_or(0))
            ),
            (Operation::Split(n), Some(i)) => format!(
                "Duración aproximada por parte: {}",
                media::format_duration(i.duration / n as f64)
            ),
            (Operation::Compress(_), None) => "Salida MP4 · dos pasadas H.264 + AAC".into(),
            _ => "Cortes por fotogramas clave · sin recodificar".into(),
        }
    }
    pub fn open_result(&mut self) {
        if let Some(r) = &self.result {
            let mut c = std::process::Command::new(if cfg!(windows) {
                "explorer.exe"
            } else {
                "xdg-open"
            });
            if let Err(e) = c.arg(&r.folder).spawn() {
                self.status = format!("No se pudo abrir la carpeta: {e}")
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn initial_and_modes() {
        let mut s = App::default();
        assert!(!s.can_start());
        assert!(matches!(s.operation(), Operation::Compress(52)));
        s.mode = 1;
        s.parts = 3;
        assert!(matches!(s.operation(), Operation::Split(5)));
        s.busy = true;
        assert!(!s.can_start());
    }
}
