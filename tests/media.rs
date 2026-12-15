use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};
use video_ligero::*;
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "video-ligero-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&p).unwrap();
        Self(p)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn source(p: &Path, gop: u32) {
    let status = Command::new("ffmpeg")
        .args([
            "-v",
            "error",
            "-y",
            "-f",
            "lavfi",
            "-i",
            "testsrc2=size=640x360:rate=25",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:sample_rate=48000",
            "-t",
            "10",
            "-c:v",
            "libx264",
            "-preset",
            "ultrafast",
            "-crf",
            "12",
            "-g",
            &gop.to_string(),
            "-sc_threshold",
            "0",
            "-c:a",
            "aac",
            "-b:a",
            "128k",
        ])
        .arg(p)
        .status()
        .unwrap();
    assert!(status.success());
}
#[test]
fn real_compression_and_split() {
    let f = Fixture::new();
    let p = f.0.join("vídeo de prueba.mp4");
    source(&p, 25);
    let original = fs::metadata(&p).unwrap().len();
    let tools = Tools::discover().unwrap();
    let c = new_cancel();
    let i = probe(&tools, &p, &c).unwrap();
    assert_eq!((i.width, i.height, i.audio), (640, 360, true));
    assert!((i.duration - 10.).abs() < 0.2);
    for (percent, min, max) in [(30, 25., 35.), (52, 50., 55.), (75, 70., 80.)] {
        let mut last = 0.;
        let r = execute(&tools, &p, &f.0, Operation::Compress(percent), &c, |p| {
            assert!(p.fraction >= last);
            last = p.fraction;
        })
        .unwrap();
        let reduction = 100. * (1. - r.bytes() as f64 / original as f64);
        println!(
            "{percent}: {original} -> {} bytes; {reduction:.2}%",
            r.bytes()
        );
        assert!(reduction >= min && reduction <= max);
        assert!(r.files[0].info.audio);
        assert!((r.files[0].info.duration - 10.).abs() < 0.2);
        assert_eq!(last, 1.);
        assert!(
            Command::new("ffmpeg")
                .args(["-v", "error", "-i"])
                .arg(&r.files[0].path)
                .args(["-f", "null", "-"])
                .status()
                .unwrap()
                .success()
        );
    }
    for n in 2..=5 {
        let r = execute(&tools, &p, &f.0, Operation::Split(n), &c, |_| {}).unwrap();
        assert_eq!(r.files.len(), n as usize);
        let durations = r.files.iter().map(|x| x.info.duration).collect::<Vec<_>>();
        println!("{n} parts: {durations:?}");
        assert!((durations.iter().sum::<f64>() - 10.).abs() < 0.6);
        for x in r.files {
            assert!(
                Command::new("ffmpeg")
                    .args(["-v", "error", "-i"])
                    .arg(x.path)
                    .args(["-f", "null", "-"])
                    .status()
                    .unwrap()
                    .success()
            );
        }
    }
    let r1 = execute(&tools, &p, &f.0, Operation::Split(2), &c, |_| {}).unwrap();
    let r2 = execute(&tools, &p, &f.0, Operation::Split(2), &c, |_| {}).unwrap();
    assert_ne!(r1.folder, r2.folder);
    assert_eq!(fs::metadata(&p).unwrap().len(), original);
    assert!(!fs::read_dir(&f.0).unwrap().any(|e| {
        e.unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".video-ligero-")
    }));
}
#[test]
fn sparse_keyframes_and_cancel() {
    let f = Fixture::new();
    let p = f.0.join("sparse.mp4");
    source(&p, 250);
    let tools = Tools::discover().unwrap();
    let c = new_cancel();
    assert!(execute(&tools, &p, &f.0, Operation::Split(5), &c, |_| {}).is_err());
    assert_eq!(fs::read_dir(&f.0).unwrap().count(), 1);
    let r = execute(&tools, &p, &f.0, Operation::Compress(52), &c, |p| {
        if p.fraction > 0.0 {
            c.store(true, Ordering::Relaxed)
        }
    });
    assert!(r.unwrap_err().contains("cancelada"));
    assert_eq!(fs::read_dir(&f.0).unwrap().count(), 1);
}
#[test]
fn other_containers_and_bad_input() {
    let f = Fixture::new();
    let p = f.0.join("source.mp4");
    source(&p, 25);
    let tools = Tools::discover().unwrap();
    let c = new_cancel();
    for ext in ["mov", "mkv", "avi"] {
        let dst = f.0.join(format!("source.{ext}"));
        assert!(
            Command::new("ffmpeg")
                .args(["-v", "error", "-i"])
                .arg(&p)
                .args(["-c", "copy"])
                .arg(&dst)
                .status()
                .unwrap()
                .success()
        );
        assert!(probe(&tools, &dst, &c).is_ok(), "{ext}");
        let r = execute(&tools, &dst, &f.0, Operation::Split(2), &c, |_| {}).unwrap();
        assert_eq!(r.files.len(), 2);
    }
    let bad = f.0.join("bad.mp4");
    fs::write(&bad, b"not a video").unwrap();
    assert!(probe(&tools, &bad, &c).is_err());
    let empty = f.0.join("empty.mp4");
    fs::write(&empty, b"").unwrap();
    assert!(probe(&tools, &empty, &c).is_err());
}
#[test]
fn sparse_large_file_and_percent_destination() {
    use std::io::Write;
    let f = Fixture::new();
    let p = f.0.join("large.mp4");
    source(&p, 25);
    let old = fs::metadata(&p).unwrap().len();
    let size = 10_000_000_000u64;
    let mut file = fs::OpenOptions::new().append(true).open(&p).unwrap();
    file.write_all(&1u32.to_be_bytes()).unwrap();
    file.write_all(b"free").unwrap();
    file.write_all(&(size - old).to_be_bytes()).unwrap();
    file.set_len(size).unwrap();
    drop(file);
    let t = Tools::discover().unwrap();
    let c = new_cancel();
    let m = probe(&t, &p, &c).unwrap();
    assert_eq!(m.bytes, size);
    assert!((m.duration - 10.).abs() < 0.2);
    // A sparse file has 10 GB logical size, not 10 GB of real video; do not read it into memory.
    let dest = f.0.join("salida 100% lista");
    fs::create_dir(&dest).unwrap();
    if cfg!(target_os = "linux") {
        let o = Command::new("df")
            .args(["-Pk", "--"])
            .arg(&dest)
            .output()
            .unwrap();
        let free = String::from_utf8_lossy(&o.stdout)
            .lines()
            .last()
            .unwrap()
            .split_whitespace()
            .nth(3)
            .unwrap()
            .parse::<u64>()
            .unwrap()
            * 1024;
        if free < 11_000_000_000 {
            println!("Large split skipped: insufficient free space");
            return;
        }
    }
    let r = execute(&t, &p, &dest, Operation::Split(2), &c, |_| {}).unwrap();
    assert_eq!(r.files.len(), 2);
    assert_eq!(fs::metadata(&p).unwrap().len(), size);
    println!(
        "10 GB logical sparse input: probe and split succeeded; {} output bytes",
        r.bytes()
    );
}
#[test]
fn silent_video_and_original_bytes() {
    let f = Fixture::new();
    let p = f.0.join("sin audio.mp4");
    assert!(
        Command::new("ffmpeg")
            .args([
                "-v",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc2=size=320x240:rate=25",
                "-t",
                "4",
                "-c:v",
                "libx264",
                "-preset",
                "ultrafast",
                "-crf",
                "10",
                "-an"
            ])
            .arg(&p)
            .status()
            .unwrap()
            .success()
    );
    let original = fs::read(&p).unwrap();
    let t = Tools::discover().unwrap();
    let c = new_cancel();
    let r = execute(&t, &p, &f.0, Operation::Compress(52), &c, |_| {}).unwrap();
    assert!(!r.files[0].info.audio);
    assert_eq!(fs::read(&p).unwrap(), original);
}
