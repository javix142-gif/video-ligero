//! Interfaz Windows nativa (Win32). Sin WebView ni dependencias de terceros.
#![allow(unsafe_op_in_unsafe_fn)]
use crate::app::App;
use std::{
    cell::RefCell,
    ffi::c_void,
    mem::{size_of, zeroed},
    path::PathBuf,
    ptr,
    time::Instant,
};
type H = isize;
type U = u32;
type P = *const u16;
#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}
#[repr(C)]
struct Msg {
    hwnd: H,
    message: U,
    wparam: usize,
    lparam: isize,
    time: U,
    pt: Point,
    private: U,
}
#[repr(C)]
struct WndClass {
    style: U,
    proc: Option<unsafe extern "system" fn(H, U, usize, isize) -> isize>,
    cls_extra: i32,
    wnd_extra: i32,
    instance: H,
    icon: H,
    cursor: H,
    background: H,
    menu: P,
    class: P,
}
#[repr(C)]
struct OpenFile {
    size: U,
    owner: H,
    instance: H,
    filter: P,
    custom_filter: *mut u16,
    max_custom: U,
    filter_index: U,
    file: *mut u16,
    max_file: U,
    file_title: *mut u16,
    max_file_title: U,
    initial_dir: P,
    title: P,
    flags: U,
    file_offset: u16,
    file_extension: u16,
    def_ext: P,
    custom: isize,
    hook: usize,
    template: P,
    reserved: *mut c_void,
    reserved2: U,
    flags_ex: U,
}
#[repr(C)]
struct BrowseInfo {
    owner: H,
    root: *const c_void,
    display: *mut u16,
    title: P,
    flags: U,
    callback: usize,
    param: isize,
    image: i32,
}
#[repr(C)]
struct CommonControls {
    size: U,
    classes: U,
}
#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassW(c: *const WndClass) -> u16;
    fn CreateWindowExW(
        ex: U,
        class: P,
        title: P,
        style: U,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: H,
        menu: H,
        instance: H,
        param: *mut c_void,
    ) -> H;
    fn DefWindowProcW(w: H, m: U, a: usize, b: isize) -> isize;
    fn GetMessageW(m: *mut Msg, w: H, min: U, max: U) -> i32;
    fn TranslateMessage(m: *const Msg) -> i32;
    fn DispatchMessageW(m: *const Msg) -> isize;
    fn PostQuitMessage(code: i32);
    fn DestroyWindow(w: H) -> i32;
    fn ShowWindow(w: H, n: i32) -> i32;
    fn UpdateWindow(w: H) -> i32;
    fn EnableWindow(w: H, b: i32) -> i32;
    fn SetWindowTextW(w: H, s: P) -> i32;
    fn SendMessageW(w: H, msg: U, a: usize, b: isize) -> isize;
    fn SetTimer(w: H, id: usize, ms: U, callback: usize) -> usize;
    fn KillTimer(w: H, id: usize) -> i32;
    fn LoadCursorW(instance: H, name: P) -> H;
    fn MessageBoxW(w: H, text: P, caption: P, kind: U) -> i32;
    fn GetSystemMetrics(n: i32) -> i32;
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(name: P) -> H;
}
#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateFontW(
        height: i32,
        width: i32,
        esc: i32,
        orient: i32,
        weight: i32,
        italic: U,
        underline: U,
        strike: U,
        charset: U,
        out: U,
        clip: U,
        quality: U,
        pitch: U,
        face: P,
    ) -> H;
    fn DeleteObject(h: H) -> i32;
}
#[link(name = "comdlg32")]
unsafe extern "system" {
    fn GetOpenFileNameW(info: *mut OpenFile) -> i32;
}
#[link(name = "shell32")]
unsafe extern "system" {
    fn SHBrowseForFolderW(info: *mut BrowseInfo) -> *mut c_void;
    fn SHGetPathFromIDListEx(id: *const c_void, path: *mut u16, len: U, flags: U) -> i32;
}
#[link(name = "ole32")]
unsafe extern "system" {
    fn CoInitializeEx(p: *mut c_void, mode: U) -> i32;
    fn CoUninitialize();
    fn CoTaskMemFree(p: *mut c_void);
}
#[link(name = "comctl32")]
unsafe extern "system" {
    fn InitCommonControlsEx(info: *const CommonControls) -> i32;
}
const CHILD: U = 0x40000000;
const VISIBLE: U = 0x10000000;
const TAB: U = 0x00010000;
const BORDER: U = 0x00800000;
const WS_VSCROLL: U = 0x00200000;
const WM_COMMAND: U = 0x111;
const WM_TIMER: U = 0x113;
const WM_CLOSE: U = 0x10;
const WM_DESTROY: U = 2;
const WM_SETFONT: U = 0x30;
const CB_ADDSTRING: U = 0x143;
const CB_GETCURSEL: U = 0x147;
const CB_SETCURSEL: U = 0x14e;
const SELECT: usize = 101;
const DEST: usize = 102;
const MODE: usize = 103;
const LEVEL: usize = 104;
const PARTS: usize = 105;
const START: usize = 106;
const CANCEL: usize = 107;
const OPEN: usize = 108;
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
fn path_from_buf(b: &[u16]) -> PathBuf {
    let n = b.iter().position(|&x| x == 0).unwrap_or(b.len());
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        PathBuf::from(std::ffi::OsString::from_wide(&b[..n]))
    }
    #[cfg(not(windows))]
    {
        PathBuf::from(String::from_utf16_lossy(&b[..n]))
    }
}
unsafe fn set(w: H, s: &str) {
    SetWindowTextW(w, wide(s).as_ptr());
}
unsafe fn control(
    parent: H,
    instance: H,
    class: &str,
    text: &str,
    style: U,
    id: usize,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    font: H,
) -> H {
    let handle = CreateWindowExW(
        0,
        wide(class).as_ptr(),
        wide(text).as_ptr(),
        CHILD | VISIBLE | style,
        x,
        y,
        w,
        h,
        parent,
        id as H,
        instance,
        ptr::null_mut(),
    );
    if handle != 0 {
        SendMessageW(handle, WM_SETFONT, font as usize, 1);
    }
    handle
}
unsafe fn combo(
    parent: H,
    i: H,
    id: usize,
    x: i32,
    y: i32,
    w: i32,
    font: H,
    items: &[&str],
    selected: usize,
) -> H {
    let h = control(
        parent,
        i,
        "COMBOBOX",
        "",
        TAB | WS_VSCROLL | 3,
        id,
        x,
        y,
        w,
        180,
        font,
    );
    for s in items {
        SendMessageW(h, CB_ADDSTRING, 0, wide(s).as_ptr() as isize);
    }
    SendMessageW(h, CB_SETCURSEL, selected, 0);
    h
}
unsafe fn pick_file(owner: H) -> Option<PathBuf> {
    let mut buffer = vec![0u16; 32768];
    let filter =
        wide("Videos (MP4, MOV, MKV, AVI)\0*.mp4;*.mov;*.mkv;*.avi\0Todos los archivos\0*.*\0");
    let title = wide("Seleccionar video");
    let mut of: OpenFile = zeroed();
    of.size = size_of::<OpenFile>() as U;
    of.owner = owner;
    of.filter = filter.as_ptr();
    of.filter_index = 1;
    of.file = buffer.as_mut_ptr();
    of.max_file = buffer.len() as U;
    of.title = title.as_ptr();
    of.flags = 0x00080000 | 0x00001000 | 0x00000800 | 0x00000008;
    if GetOpenFileNameW(&mut of) != 0 {
        Some(path_from_buf(&buffer))
    } else {
        None
    }
}
unsafe fn pick_folder(owner: H) -> Option<PathBuf> {
    let mut display = vec![0u16; 260];
    let mut path = vec![0u16; 32768];
    let title = wide("Seleccionar carpeta para guardar resultados");
    let mut info = BrowseInfo {
        owner,
        root: ptr::null(),
        display: display.as_mut_ptr(),
        title: title.as_ptr(),
        flags: 0x41,
        callback: 0,
        param: 0,
        image: 0,
    };
    let id = SHBrowseForFolderW(&mut info);
    if id.is_null() {
        return None;
    }
    let ok = SHGetPathFromIDListEx(id, path.as_mut_ptr(), path.len() as U, 0);
    CoTaskMemFree(id);
    if ok != 0 {
        Some(path_from_buf(&path))
    } else {
        None
    }
}
struct Ui {
    app: App,
    file: H,
    meta: H,
    dest: H,
    estimate: H,
    status: H,
    select: H,
    folder: H,
    mode: H,
    level: H,
    parts: H,
    start: H,
    cancel: H,
    open: H,
    progress: H,
    smoke: bool,
    created: Instant,
}
impl Ui {
    unsafe fn refresh(&self) {
        for (h, s) in [
            (self.file, self.app.file_label()),
            (self.meta, self.app.metadata()),
            (self.dest, self.app.destination()),
            (self.estimate, self.app.estimate()),
            (
                self.status,
                format!(
                    "{:.0}% · {}",
                    self.app.progress * 100.,
                    self.app.status.replace('\n', "\r\n")
                ),
            ),
        ] {
            set(h, &s)
        }
        for h in [self.select, self.folder, self.mode, self.level, self.parts] {
            EnableWindow(h, (!self.app.busy) as i32);
        }
        EnableWindow(self.start, self.app.can_start() as i32);
        EnableWindow(self.cancel, self.app.busy as i32);
        EnableWindow(self.open, self.app.result.is_some() as i32);
        ShowWindow(self.level, if self.app.mode == 0 { 5 } else { 0 });
        ShowWindow(self.parts, if self.app.mode == 1 { 5 } else { 0 });
        SendMessageW(
            self.progress,
            0x402,
            (self.app.progress * 1000.) as usize,
            0,
        );
    }
}
thread_local! {static UI:RefCell<Option<Ui>>=const{RefCell::new(None)};}
unsafe extern "system" fn wndproc(w: H, m: U, a: usize, b: isize) -> isize {
    match m {
        WM_COMMAND => {
            let id = a & 0xffff;
            let code = (a >> 16) & 0xffff;
            if (id == SELECT || id == DEST) && code == 0 {
                // El diálogo tiene un loop modal; no retener el préstamo del estado durante su ejecución.
                let p = if id == SELECT {
                    pick_file(w)
                } else {
                    pick_folder(w)
                };
                if let Some(p) = p {
                    UI.with(|s| {
                        if let Ok(mut s) = s.try_borrow_mut() {
                            if let Some(u) = s.as_mut() {
                                if id == SELECT {
                                    u.app.select(p)
                                } else {
                                    u.app.output = Some(p)
                                }
                                u.refresh();
                            }
                        }
                    });
                }
            } else {
                UI.with(|s| {
                    if let Ok(mut s) = s.try_borrow_mut() {
                        if let Some(u) = s.as_mut() {
                            match (id, code) {
                                (START, 0) => u.app.start(),
                                (CANCEL, 0) => u.app.cancel(),
                                (OPEN, 0) => u.app.open_result(),
                                (MODE, 1) => {
                                    u.app.mode =
                                        SendMessageW(u.mode, CB_GETCURSEL, 0, 0).max(0) as usize
                                }
                                (LEVEL, 1) => {
                                    u.app.level =
                                        SendMessageW(u.level, CB_GETCURSEL, 0, 0).max(0) as usize
                                }
                                (PARTS, 1) => {
                                    u.app.parts =
                                        SendMessageW(u.parts, CB_GETCURSEL, 0, 0).max(0) as usize
                                }
                                _ => {}
                            }
                            u.refresh();
                        }
                    }
                });
            }
            0
        }
        WM_TIMER => {
            let close = UI.with(|s| {
                if let Ok(mut s) = s.try_borrow_mut() {
                    if let Some(u) = s.as_mut() {
                        if u.app.poll() {
                            u.refresh()
                        }
                        return (u.app.closing && !u.app.busy)
                            || (u.smoke && u.created.elapsed().as_secs_f64() > 1.2);
                    }
                }
                false
            });
            if close {
                DestroyWindow(w);
            }
            0
        }
        WM_CLOSE => {
            let close = UI.with(|s| {
                if let Ok(mut s) = s.try_borrow_mut() {
                    if let Some(u) = s.as_mut() {
                        if u.app.busy {
                            u.app.closing = true;
                            u.app.cancel();
                            u.refresh();
                            return false;
                        }
                    }
                }
                true
            });
            if close {
                DestroyWindow(w);
            }
            0
        }
        WM_DESTROY => {
            KillTimer(w, 1);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(w, m, a, b),
    }
}
pub fn run(prefill: Option<PathBuf>, smoke: bool) -> video_ligero::Result<()> {
    unsafe {
        let co = CoInitializeEx(ptr::null_mut(), 2);
        let controls = CommonControls {
            size: size_of::<CommonControls>() as U,
            classes: 0x20,
        };
        InitCommonControlsEx(&controls);
        let instance = GetModuleHandleW(ptr::null());
        let class = wide("VideoLigeroNativeWindow");
        let wc = WndClass {
            style: 0,
            proc: Some(wndproc),
            cls_extra: 0,
            wnd_extra: 0,
            instance,
            icon: 0,
            cursor: LoadCursorW(0, 32512usize as P),
            background: 16,
            menu: ptr::null(),
            class: class.as_ptr(),
        };
        if RegisterClassW(&wc) == 0 {
            if co >= 0 {
                CoUninitialize()
            }
            return Err("No se pudo registrar la ventana.".into());
        }
        let width = 710;
        let height = 626;
        let x = ((GetSystemMetrics(0) - width) / 2).max(0);
        let y = ((GetSystemMetrics(1) - height) / 2).max(0);
        let window = CreateWindowExW(
            0,
            class.as_ptr(),
            wide("Video Ligero").as_ptr(),
            0x00c00000 | 0x00080000 | 0x00020000,
            x,
            y,
            width,
            height,
            0,
            0,
            instance,
            ptr::null_mut(),
        );
        if window == 0 {
            if co >= 0 {
                CoUninitialize()
            }
            return Err("No se pudo crear la ventana.".into());
        }
        let font = CreateFontW(
            -16,
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            wide("Segoe UI").as_ptr(),
        );
        let bold = CreateFontW(
            -17,
            0,
            0,
            0,
            600,
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            wide("Segoe UI").as_ptr(),
        );
        let heading = CreateFontW(
            -29,
            0,
            0,
            0,
            700,
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            wide("Segoe UI").as_ptr(),
        );
        let label =
            |s: &str, x, y, w, h, f| control(window, instance, "STATIC", s, 0, 0, x, y, w, h, f);
        let button = |s: &str, id, x, y, w, h| {
            control(window, instance, "BUTTON", s, TAB, id, x, y, w, h, font)
        };
        label("Video Ligero", 22, 15, 655, 39, heading);
        label(
            "Comprime y divide videos · procesamiento local, sin Internet",
            24,
            56,
            655,
            24,
            font,
        );
        label("1. Seleccionar video", 24, 94, 650, 23, bold);
        let file = label("", 24, 124, 487, 26, font);
        let select = button("Examinar…", SELECT, 535, 119, 130, 32);
        let meta = label("", 24, 157, 640, 22, font);
        label("2. Elegir operación", 24, 192, 645, 24, bold);
        let mode = combo(
            window,
            instance,
            MODE,
            24,
            221,
            285,
            font,
            &["Comprimir video", "Dividir video"],
            0,
        );
        let level = combo(
            window,
            instance,
            LEVEL,
            325,
            221,
            340,
            font,
            &["Suave · 30% menos", "Media · 52% menos", "Alta · 75% menos"],
            1,
        );
        let parts = combo(
            window,
            instance,
            PARTS,
            325,
            221,
            340,
            font,
            &["2 partes", "3 partes", "4 partes", "5 partes"],
            0,
        );
        let estimate = label("", 24, 263, 640, 24, font);
        label("3. Carpeta de destino", 24, 301, 640, 24, bold);
        let dest = label("", 24, 333, 490, 42, font);
        let folder = button("Cambiar…", DEST, 535, 328, 130, 32);
        let start = button("Iniciar procesamiento", START, 24, 383, 304, 39);
        let cancel = button("Cancelar", CANCEL, 340, 383, 132, 39);
        let open = button("Abrir resultados", OPEN, 484, 383, 181, 39);
        let progress = control(
            window,
            instance,
            "msctls_progress32",
            "",
            0,
            0,
            24,
            437,
            641,
            20,
            font,
        );
        SendMessageW(progress, 0x406, 0, 1000);
        let status = control(
            window,
            instance,
            "EDIT",
            "",
            BORDER | WS_VSCROLL | 0x0004 | 0x0800 | 0x0040,
            0,
            24,
            472,
            641,
            92,
            font,
        );
        let required = [
            file, select, meta, mode, level, parts, estimate, dest, folder, start, cancel, open,
            progress, status,
        ];
        if required.contains(&0) {
            MessageBoxW(
                window,
                wide("No fue posible inicializar los controles.").as_ptr(),
                wide("Video Ligero").as_ptr(),
                0x10,
            );
            DestroyWindow(window);
            for h in [font, bold, heading] {
                DeleteObject(h);
            }
            if co >= 0 {
                CoUninitialize()
            }
            return Err("Controles no disponibles".into());
        }
        let mut app = App::default();
        if let Some(p) = prefill {
            app.select(p)
        }
        let u = Ui {
            app,
            file,
            meta,
            dest,
            estimate,
            status,
            select,
            folder,
            mode,
            level,
            parts,
            start,
            cancel,
            open,
            progress,
            smoke,
            created: Instant::now(),
        };
        u.refresh();
        UI.with(|s| *s.borrow_mut() = Some(u));
        SetTimer(window, 1, 100, 0);
        ShowWindow(window, 5);
        UpdateWindow(window);
        let mut msg: Msg = zeroed();
        loop {
            let r = GetMessageW(&mut msg, 0, 0, 0);
            if r <= 0 {
                break;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        UI.with(|s| *s.borrow_mut() = None);
        for h in [font, bold, heading] {
            DeleteObject(h);
        }
        if co >= 0 {
            CoUninitialize()
        }
        Ok(())
    }
}
