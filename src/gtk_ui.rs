//! GTK3 del sistema; sin dependencias de crates.io. La interfaz Windows usa Win32.
use crate::app::App;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::{
    ffi::{CStr, CString, c_char, c_void},
    path::PathBuf,
    ptr,
    time::Instant,
};
type W = *mut c_void;
#[link(name = "libgtk-3.so.0", kind = "dylib", modifiers = "+verbatim")]
unsafe extern "C" {
    fn gtk_init_check(argc: *mut i32, argv: *mut *mut *mut c_char) -> i32;
    fn gtk_window_new(kind: i32) -> W;
    fn gtk_window_set_title(w: W, s: *const c_char);
    fn gtk_window_set_default_size(w: W, x: i32, y: i32);
    fn gtk_window_set_resizable(w: W, v: i32);
    fn gtk_container_set_border_width(w: W, b: u32);
    fn gtk_container_add(w: W, c: W);
    fn gtk_box_new(o: i32, s: i32) -> W;
    fn gtk_box_pack_start(w: W, c: W, e: i32, f: i32, p: u32);
    fn gtk_label_new(s: *const c_char) -> W;
    fn gtk_label_set_text(w: W, s: *const c_char);
    fn gtk_label_set_markup(w: W, s: *const c_char);
    fn gtk_label_set_xalign(w: W, x: f32);
    fn gtk_label_set_line_wrap(w: W, v: i32);
    fn gtk_label_set_selectable(w: W, v: i32);
    fn gtk_label_set_max_width_chars(w: W, v: i32);
    fn gtk_label_set_ellipsize(w: W, v: i32);
    fn gtk_scrolled_window_new(a: W, b: W) -> W;
    fn gtk_scrolled_window_set_policy(w: W, h: i32, v: i32);
    fn gtk_text_view_new() -> W;
    fn gtk_text_view_set_editable(w: W, v: i32);
    fn gtk_text_view_set_cursor_visible(w: W, v: i32);
    fn gtk_text_view_set_wrap_mode(w: W, v: i32);
    fn gtk_text_view_get_buffer(w: W) -> W;
    fn gtk_text_buffer_set_text(w: W, s: *const c_char, n: i32);
    fn gtk_button_new_with_label(s: *const c_char) -> W;
    fn gtk_combo_box_text_new() -> W;
    fn gtk_combo_box_text_append_text(w: W, s: *const c_char);
    fn gtk_combo_box_set_active(w: W, n: i32);
    fn gtk_combo_box_get_active(w: W) -> i32;
    fn gtk_widget_set_sensitive(w: W, v: i32);
    fn gtk_widget_show_all(w: W);
    fn gtk_widget_show(w: W);
    fn gtk_widget_hide(w: W);
    fn gtk_widget_destroy(w: W);
    fn gtk_widget_set_size_request(w: W, x: i32, y: i32);
    fn gtk_widget_set_name(w: W, s: *const c_char);
    fn gtk_progress_bar_new() -> W;
    fn gtk_progress_bar_set_fraction(w: W, v: f64);
    fn gtk_progress_bar_set_show_text(w: W, v: i32);
    fn gtk_file_chooser_dialog_new(
        title: *const c_char,
        parent: W,
        action: i32,
        first: *const c_char,
        ...
    ) -> W;
    fn gtk_dialog_run(w: W) -> i32;
    fn gtk_file_chooser_get_filename(w: W) -> *mut c_char;
    fn gtk_file_chooser_set_current_folder(w: W, p: *const c_char) -> i32;
    fn gtk_file_filter_new() -> W;
    fn gtk_file_filter_set_name(w: W, s: *const c_char);
    fn gtk_file_filter_add_pattern(w: W, s: *const c_char);
    fn gtk_file_chooser_add_filter(w: W, f: W);
    fn gtk_css_provider_new() -> W;
    fn gtk_css_provider_load_from_data(w: W, s: *const c_char, n: isize, error: *mut W) -> i32;
    fn gtk_style_context_add_provider_for_screen(s: W, p: W, priority: u32);
    fn gtk_main();
    fn gtk_main_quit();
}
#[link(name = "libgdk-3.so.0", kind = "dylib", modifiers = "+verbatim")]
unsafe extern "C" {
    fn gdk_screen_get_default() -> W;
}
#[link(name = "libgobject-2.0.so.0", kind = "dylib", modifiers = "+verbatim")]
unsafe extern "C" {
    fn g_signal_connect_data(
        instance: W,
        signal: *const c_char,
        handler: *const c_void,
        data: W,
        notify: *const c_void,
        flags: u32,
    ) -> u64;
    fn g_object_unref(p: W);
}
#[link(name = "libglib-2.0.so.0", kind = "dylib", modifiers = "+verbatim")]
unsafe extern "C" {
    fn g_free(p: W);
    fn g_timeout_add(ms: u32, fun: unsafe extern "C" fn(W) -> i32, data: W) -> u32;
}
fn cs(s: &str) -> CString {
    CString::new(s.replace('\0', "�")).unwrap()
}
struct Ui {
    app: App,
    window: W,
    file: W,
    meta: W,
    select: W,
    mode: W,
    level: W,
    parts: W,
    estimate: W,
    folder: W,
    folder_button: W,
    start: W,
    cancel: W,
    open: W,
    progress: W,
    status: W,
    smoke: bool,
    created: Instant,
}
impl Ui {
    fn refresh(&self) {
        unsafe {
            for (w, s) in [
                (self.file, self.app.file_label()),
                (self.meta, self.app.metadata()),
                (self.folder, self.app.destination()),
                (self.estimate, self.app.estimate()),
            ] {
                gtk_label_set_text(w, cs(&s).as_ptr());
            }
            gtk_text_buffer_set_text(
                gtk_text_view_get_buffer(self.status),
                cs(&self.app.status).as_ptr(),
                -1,
            );
            for w in [
                self.select,
                self.mode,
                self.level,
                self.parts,
                self.folder_button,
            ] {
                gtk_widget_set_sensitive(w, (!self.app.busy) as i32)
            }
            gtk_widget_set_sensitive(self.start, self.app.can_start() as i32);
            gtk_widget_set_sensitive(self.cancel, self.app.busy as i32);
            gtk_widget_set_sensitive(self.open, self.app.result.is_some() as i32);
            if self.app.mode == 0 {
                gtk_widget_show(self.level);
                gtk_widget_hide(self.parts)
            } else {
                gtk_widget_hide(self.level);
                gtk_widget_show(self.parts)
            }
            gtk_progress_bar_set_fraction(self.progress, self.app.progress);
        }
    }
}
unsafe extern "C" fn clicked(w: W, data: W) {
    unsafe {
        let u = data.cast::<Ui>();
        if w == (*u).select || w == (*u).folder_button {
            let folder = w == (*u).folder_button;
            let parent = (*u).window;
            let current = (*u).app.output.clone();
            let d = gtk_file_chooser_dialog_new(
                cs(if folder {
                    "Elegir carpeta de destino"
                } else {
                    "Seleccionar video"
                })
                .as_ptr(),
                parent,
                if folder { 2 } else { 0 },
                cs("Cancelar").as_ptr(),
                -6i32,
                cs(if folder { "Seleccionar" } else { "Abrir" }).as_ptr(),
                -3i32,
                ptr::null::<c_char>(),
            );
            if let Some(p) = current {
                if let Ok(s) = CString::new(p.as_os_str().as_bytes()) {
                    gtk_file_chooser_set_current_folder(d, s.as_ptr());
                }
            }
            if !folder {
                let f = gtk_file_filter_new();
                gtk_file_filter_set_name(f, cs("Videos MP4, MOV, MKV, AVI").as_ptr());
                for p in [
                    "*.mp4", "*.MP4", "*.mov", "*.MOV", "*.mkv", "*.MKV", "*.avi", "*.AVI",
                ] {
                    gtk_file_filter_add_pattern(f, cs(p).as_ptr());
                }
                gtk_file_chooser_add_filter(d, f);
            }
            let path = if gtk_dialog_run(d) == -3 {
                let p = gtk_file_chooser_get_filename(d);
                if p.is_null() {
                    None
                } else {
                    let bytes = CStr::from_ptr(p).to_bytes().to_vec();
                    g_free(p.cast());
                    Some(PathBuf::from(std::ffi::OsString::from_vec(bytes)))
                }
            } else {
                None
            };
            gtk_widget_destroy(d);
            if let Some(p) = path {
                if folder {
                    (*u).app.output = Some(p)
                } else {
                    (*u).app.select(p)
                }
            }
        } else if w == (*u).start {
            (*u).app.start()
        } else if w == (*u).cancel {
            (*u).app.cancel()
        } else if w == (*u).open {
            (*u).app.open_result()
        }
        (*u).refresh();
    }
}
unsafe extern "C" fn changed(w: W, data: W) {
    unsafe {
        let u = &mut *data.cast::<Ui>();
        let n = gtk_combo_box_get_active(w).max(0) as usize;
        if w == u.mode {
            u.app.mode = n
        } else if w == u.level {
            u.app.level = n
        } else if w == u.parts {
            u.app.parts = n
        }
        u.refresh();
    }
}
unsafe extern "C" fn tick(data: W) -> i32 {
    unsafe {
        let u = &mut *data.cast::<Ui>();
        if u.app.poll() {
            u.refresh()
        }
        if (u.app.closing && !u.app.busy) || (u.smoke && u.created.elapsed().as_secs_f64() > 1.2) {
            gtk_widget_destroy(u.window);
            return 0;
        }
        1
    }
}
unsafe extern "C" fn close(_: W, _: W, data: W) -> i32 {
    unsafe {
        let u = &mut *data.cast::<Ui>();
        if u.app.busy {
            u.app.closing = true;
            u.app.cancel();
            u.refresh();
            1
        } else {
            0
        }
    }
}
unsafe extern "C" fn destroyed(_: W, _: W) {
    unsafe { gtk_main_quit() }
}
fn pack(parent: W, child: W, expand: bool) {
    unsafe { gtk_box_pack_start(parent, child, expand as i32, expand as i32, 0) }
}
fn label(s: &str) -> W {
    unsafe {
        let w = gtk_label_new(cs(s).as_ptr());
        gtk_label_set_xalign(w, 0.);
        gtk_label_set_line_wrap(w, 1);
        w
    }
}
fn markup(s: &str) -> W {
    unsafe {
        let w = label("");
        gtk_label_set_markup(w, cs(s).as_ptr());
        w
    }
}
fn button(s: &str) -> W {
    unsafe { gtk_button_new_with_label(cs(s).as_ptr()) }
}
fn combo(items: &[&str], selected: i32) -> W {
    unsafe {
        let w = gtk_combo_box_text_new();
        for s in items {
            gtk_combo_box_text_append_text(w, cs(s).as_ptr())
        }
        gtk_combo_box_set_active(w, selected);
        w
    }
}
fn connect(w: W, name: &str, handler: *const c_void, data: W) {
    unsafe {
        g_signal_connect_data(w, cs(name).as_ptr(), handler, data, ptr::null(), 0);
    }
}
pub fn run(prefill: Option<PathBuf>, smoke: bool) -> video_ligero::Result<()> {
    unsafe {
        if gtk_init_check(ptr::null_mut(), ptr::null_mut()) == 0 {
            return Err(
                "No se encontró una sesión gráfica GTK. Usa los comandos probe, compress o split."
                    .into(),
            );
        }
        let css = "window { background: #f4f7fa; } #heading { color: #173447; } #muted { color: #526979; } #panel { background: white; border: 1px solid #dbe3ea; border-radius: 8px; padding: 10px; } #start { background-image: none; background-color: #176b82; color: white; font-weight: bold; } #start:disabled { background-color: #bac8cf; color: #fff; } #result, #result text { background-color: #f4f7fa; font-size: 13px; } button { padding: 5px 10px; } progressbar trough, progressbar progress { min-height: 8px; }";
        let provider = gtk_css_provider_new();
        gtk_css_provider_load_from_data(provider, cs(css).as_ptr(), -1, ptr::null_mut());
        gtk_style_context_add_provider_for_screen(gdk_screen_get_default(), provider, 600);
        g_object_unref(provider);
        let window = gtk_window_new(0);
        gtk_window_set_title(window, cs("Video Ligero").as_ptr());
        gtk_window_set_default_size(window, 690, 620);
        gtk_window_set_resizable(window, 0);
        gtk_container_set_border_width(window, 18);
        let root = gtk_box_new(1, 8);
        gtk_container_add(window, root);
        let header = markup("<span size='xx-large' weight='bold'>Video Ligero</span>");
        gtk_widget_set_name(header, cs("heading").as_ptr());
        pack(root, header, false);
        let sub = label("Comprime y divide videos · sin subir archivos a Internet");
        gtk_widget_set_name(sub, cs("muted").as_ptr());
        pack(root, sub, false);
        let input = gtk_box_new(1, 6);
        gtk_widget_set_name(input, cs("panel").as_ptr());
        pack(root, input, false);
        pack(input, markup("<b>1. Seleccionar video</b>"), false);
        let row = gtk_box_new(0, 10);
        pack(input, row, false);
        let file = label("");
        gtk_label_set_line_wrap(file, 0);
        gtk_label_set_ellipsize(file, 2);
        gtk_label_set_max_width_chars(file, 48);
        gtk_label_set_selectable(file, 1);
        pack(row, file, true);
        let select = button("Examinar…");
        pack(row, select, false);
        let meta = label("");
        gtk_widget_set_name(meta, cs("muted").as_ptr());
        pack(input, meta, false);
        let operation = gtk_box_new(1, 8);
        gtk_widget_set_name(operation, cs("panel").as_ptr());
        pack(root, operation, false);
        pack(operation, markup("<b>2. Elegir operación</b>"), false);
        let mode = combo(&["Comprimir video", "Dividir video"], 0);
        pack(operation, mode, false);
        let level = combo(
            &["Suave · 30% menos", "Media · 52% menos", "Alta · 75% menos"],
            1,
        );
        let parts = combo(&["2 partes", "3 partes", "4 partes", "5 partes"], 0);
        pack(operation, level, false);
        pack(operation, parts, false);
        let estimate = label("");
        gtk_widget_set_name(estimate, cs("muted").as_ptr());
        pack(operation, estimate, false);
        let dest = gtk_box_new(1, 6);
        gtk_widget_set_name(dest, cs("panel").as_ptr());
        pack(root, dest, false);
        pack(dest, markup("<b>3. Carpeta de destino</b>"), false);
        let drow = gtk_box_new(0, 10);
        pack(dest, drow, false);
        let folder = label("");
        gtk_label_set_line_wrap(folder, 0);
        gtk_label_set_ellipsize(folder, 2);
        gtk_label_set_max_width_chars(folder, 48);
        gtk_label_set_selectable(folder, 1);
        pack(drow, folder, true);
        let folder_button = button("Cambiar…");
        pack(drow, folder_button, false);
        let actions = gtk_box_new(0, 8);
        pack(root, actions, false);
        let start = button("Iniciar procesamiento");
        gtk_widget_set_name(start, cs("start").as_ptr());
        pack(actions, start, true);
        let cancel = button("Cancelar");
        pack(actions, cancel, false);
        let open = button("Abrir resultados");
        pack(actions, open, false);
        let progress = gtk_progress_bar_new();
        gtk_progress_bar_set_show_text(progress, 1);
        pack(root, progress, false);
        let scroll = gtk_scrolled_window_new(ptr::null_mut(), ptr::null_mut());
        gtk_scrolled_window_set_policy(scroll, 2, 1);
        gtk_widget_set_size_request(scroll, -1, 70);
        let status = gtk_text_view_new();
        gtk_widget_set_name(status, cs("result").as_ptr());
        gtk_text_view_set_editable(status, 0);
        gtk_text_view_set_cursor_visible(status, 0);
        gtk_text_view_set_wrap_mode(status, 3);
        gtk_container_add(scroll, status);
        pack(root, scroll, true);
        let mut app = App::default();
        if let Some(p) = prefill {
            app.select(p)
        }
        let raw = Box::into_raw(Box::new(Ui {
            app,
            window,
            file,
            meta,
            select,
            mode,
            level,
            parts,
            estimate,
            folder,
            folder_button,
            start,
            cancel,
            open,
            progress,
            status,
            smoke,
            created: Instant::now(),
        }));
        let data = raw.cast();
        for w in [select, folder_button, start, cancel, open] {
            connect(w, "clicked", clicked as *const c_void, data)
        }
        for w in [mode, level, parts] {
            connect(w, "changed", changed as *const c_void, data)
        }
        connect(window, "delete-event", close as *const c_void, data);
        connect(window, "destroy", destroyed as *const c_void, data);
        gtk_widget_show_all(window);
        (*raw).refresh();
        g_timeout_add(100, tick, data);
        gtk_main();
        drop(Box::from_raw(raw));
        Ok(())
    }
}
