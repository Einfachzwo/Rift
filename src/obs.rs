//! Private, video-only OBS Studio 33 capture for a dedicated Windows x64 helper.
//! No plugin discovery, frontend, audio subsystem, profile or scene collection.
//! ABI from obsproject/obs-studio 33.0.3, libobs/{obs.h,media-io/video-io.h}.
use std::{
    env,
    ffi::{c_char, c_int, c_void, CStr},
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    sync::Mutex,
    thread,
    time::{Duration, Instant},
};

use crate::capture_runtime::Paths;

type Handle = *mut c_void;
type Text = *const c_char;
pub type Callback = unsafe extern "C" fn(Handle, *mut VideoData);
type Logger = unsafe extern "C" fn(c_int, Text, Handle, Handle);
static ONE: Mutex<()> = Mutex::new(());

#[repr(C)]
pub struct VideoData {
    pub data: [*mut u8; 8],
    pub linesize: [u32; 8],
    pub timestamp: u64,
}

#[repr(C)]
struct VideoInfo {
    graphics_module: Text,
    fps_num: u32,
    fps_den: u32,
    base_width: u32,
    base_height: u32,
    output_width: u32,
    output_height: u32,
    output_format: c_int,
    adapter: u32,
    gpu_conversion: bool,
    colorspace: c_int,
    range: c_int,
    scale_type: c_int,
}
const _: () = {
    assert!(std::mem::size_of::<VideoInfo>() == 56);
    assert!(std::mem::offset_of!(VideoInfo, colorspace) == 44);
    assert!(std::mem::size_of::<VideoData>() == 104);
    assert!(std::mem::offset_of!(VideoData, timestamp) == 96);
};

#[link(name = "kernel32")]
extern "system" {
    fn SetDefaultDllDirectories(flags: u32) -> i32;
    fn AddDllDirectory(path: *const u16) -> Handle;
    fn RemoveDllDirectory(cookie: Handle) -> i32;
    fn LoadLibraryExW(path: *const u16, file: Handle, flags: u32) -> Handle;
    fn GetProcAddress(module: Handle, name: Text) -> *const c_void;
    fn FreeLibrary(module: Handle) -> i32;
}

struct Runtime {
    paths: Paths,
    lib: Handle,
    cookie: Handle,
    cwd: PathBuf,
}
fn wide(s: &Path) -> Vec<u16> {
    s.as_os_str().encode_wide().chain([0]).collect()
}
impl Runtime {
    fn load() -> Result<Self, String> {
        // The helper must be a separate process: OBS on Windows also looks
        // for its built-in shaders relative to the process working directory.
        let cwd = env::current_dir().map_err(|e| e.to_string())?;
        let mut rt = Self {
            paths: Paths::verified()?,
            lib: null_mut(),
            cookie: null_mut(),
            cwd,
        };
        env::set_current_dir(&rt.paths.bin).map_err(|e| e.to_string())?;
        const DLL_LOAD_DIR: u32 = 0x100;
        const SYSTEM32: u32 = 0x800;
        // Restrict dependent DLL lookup to the verified folder and System32.
        // This runs only inside Rift's separate, single-purpose capture worker.
        unsafe {
            const USER_DIRS: u32 = 0x400;
            if SetDefaultDllDirectories(USER_DIRS | SYSTEM32) == 0 {
                return Err("Cannot restrict library search paths".into());
            }
            rt.cookie = AddDllDirectory(wide(&rt.paths.bin).as_ptr());
            if rt.cookie.is_null() {
                return Err(format!(
                    "OBS dependencies: {}",
                    std::io::Error::last_os_error()
                ));
            }
            rt.lib = LoadLibraryExW(
                wide(&rt.paths.core).as_ptr(),
                null_mut(),
                DLL_LOAD_DIR | USER_DIRS | SYSTEM32,
            );
            if rt.lib.is_null() {
                return Err(format!("OBS core: {}", std::io::Error::last_os_error()));
            }
        }
        Ok(rt)
    }
}
impl Drop for Runtime {
    fn drop(&mut self) {
        unsafe {
            if !self.lib.is_null() {
                FreeLibrary(self.lib);
            }
            if !self.cookie.is_null() {
                RemoveDllDirectory(self.cookie);
            }
        }
        let _ = env::set_current_dir(&self.cwd);
    }
}

// Each symbol has a concrete signature. Keep the module live throughout use.
macro_rules! exports{
    ($($name:ident:$sig:ty),* $(,)?)=>{
        struct Api { $($name:$sig,)* }
        impl Api{
            fn resolve(rt:&Runtime)->Result<Self,String>{
                Ok(Self{$($name:{
                    let p=unsafe{GetProcAddress(rt.lib,concat!(stringify!($name),"\0").as_ptr().cast())};
                    if p.is_null(){return Err(format!("OBS Studio 33 export missing: {}",stringify!($name)))}
                    // SAFETY: declarations below match the C ABI for OBS 33 x64.
                    unsafe{std::mem::transmute::<*const c_void,$sig>(p)}
                },)*})
            }
        }
    };
}
exports! {
    base_set_log_handler:unsafe extern "C" fn(Logger,Handle),
    obs_get_version:unsafe extern "C" fn()->u32,
    obs_add_data_path:unsafe extern "C" fn(Text),
    obs_startup:unsafe extern "C" fn(Text,Text,Handle)->bool,
    obs_shutdown:unsafe extern "C" fn(),
    obs_reset_video:unsafe extern "C" fn(*mut VideoInfo)->c_int,
    obs_open_module:unsafe extern "C" fn(*mut Handle,Text,Text)->c_int,
    obs_init_module:unsafe extern "C" fn(Handle)->bool,
    obs_post_load_modules:unsafe extern "C" fn(),
    obs_data_create:unsafe extern "C" fn()->Handle,
    obs_data_set_string:unsafe extern "C" fn(Handle,Text,Text),
    obs_data_set_bool:unsafe extern "C" fn(Handle,Text,bool),
    obs_data_set_int:unsafe extern "C" fn(Handle,Text,i64),
    obs_data_release:unsafe extern "C" fn(Handle),
    obs_source_create_private:unsafe extern "C" fn(Text,Text,Handle)->Handle,
    obs_set_output_source:unsafe extern "C" fn(u32,Handle),
    obs_source_active:unsafe extern "C" fn(Handle)->bool,
    obs_source_get_width:unsafe extern "C" fn(Handle)->u32,
    obs_source_get_height:unsafe extern "C" fn(Handle)->u32,
    obs_source_release:unsafe extern "C" fn(Handle),
    obs_add_raw_video_callback:unsafe extern "C" fn(*const c_void,Callback,Handle),
    obs_remove_raw_video_callback:unsafe extern "C" fn(Callback,Handle),
}

// Never use libobs's default stdout logger on the raw NV12 pipe.
unsafe extern "C" fn muted(_: c_int, _: Text, _: Handle, _: Handle) {}
struct Session<'a> {
    api: &'a Api,
    source: Handle,
    registered: Option<(Callback, Handle)>,
}
impl Drop for Session<'_> {
    fn drop(&mut self) {
        unsafe {
            if let Some((cb, ctx)) = self.registered.take() {
                (self.api.obs_remove_raw_video_callback)(cb, ctx);
            }
            if !self.source.is_null() {
                (self.api.obs_set_output_source)(0, null_mut());
                (self.api.obs_source_release)(self.source);
            }
            (self.api.obs_shutdown)();
        }
    }
}

// Smoke-test the signed-off package without a live source or any device.
pub fn check_package() -> Result<(), String> {
    let rt = Runtime::load()?;
    let api = Api::resolve(&rt)?;
    if unsafe { (api.obs_get_version)() } != (33 << 24 | 3) {
        return Err("Wrong libobs version".into());
    }
    eprintln!("runtime=bundled verified=1 version=33.0.3");
    Ok(())
}

fn valid_selector(selector: &CStr) -> bool {
    let mut fields = selector.to_bytes().split(|&b| b == b':');
    fields.next().is_some_and(|s| !s.is_empty())
        && fields.next() == Some(b"GLFW30")
        && fields
            .next()
            .is_some_and(|s| s.eq_ignore_ascii_case(b"GeometryDash.exe"))
        && fields.next().is_none()
}

/// Run only in a dedicated helper. The caller must enforce exact foreground
/// window identity in keep() and keep ctx valid until this function returns.
/// The callback runs on OBS's video thread and must not unwind or block.
#[allow(clippy::too_many_arguments, clippy::not_unsafe_ptr_arg_deref)]
pub fn capture(
    selector: &CStr,
    w: u32,
    h: u32,
    fps: u32,
    cursor: bool,
    cb: Callback,
    ctx: Handle,
    mut keep: impl FnMut() -> bool,
) -> Result<(), String> {
    if !valid_selector(selector) {
        return Err("Invalid Geometry Dash window selector.".into());
    }
    if !(4..=16384).contains(&w)
        || !(2..=16384).contains(&h)
        || !w.is_multiple_of(4)
        || !h.is_multiple_of(2)
        || !(1..=240).contains(&fps)
    {
        return Err("Invalid NV12 size or frame rate.".into());
    }
    if !keep() {
        return Ok(());
    }
    let _one = ONE
        .try_lock()
        .map_err(|_| "OBS helper is already active.")?;
    let rt = Runtime::load()?;
    let api = Api::resolve(&rt)?;
    // SAFETY: opaque OBS objects remain owned by Session through callback
    // removal and shutdown. Strings are immutable and NUL-terminated.
    unsafe {
        (api.base_set_log_handler)(muted, null_mut());
        if (api.obs_get_version)() != (33 << 24 | 3) {
            return Err("Rift capture components do not match this build.".into());
        }
        (api.obs_add_data_path)(rt.paths.shaders.as_ptr());
        if !(api.obs_startup)(c"en-US".as_ptr(), rt.paths.config.as_ptr(), null_mut()) {
            return Err("OBS startup failed.".into());
        }
        let mut session = Session {
            api: &api,
            source: null_mut(),
            registered: None,
        };
        let mut info = VideoInfo {
            graphics_module: rt.paths.renderer.as_ptr(),
            fps_num: fps,
            fps_den: 1,
            base_width: w,
            base_height: h,
            output_width: w,
            output_height: h,
            output_format: 2,
            adapter: 0,
            gpu_conversion: true,
            colorspace: 2,
            range: 1,
            scale_type: 3,
        };
        let status = (api.obs_reset_video)(&mut info);
        if status != 0
            || info.output_width != w
            || info.output_height != h
            || info.output_format != 2
        {
            return Err(format!(
                "OBS Direct3D 11 NV12 initialization failed ({status})."
            ));
        }
        if !keep() {
            return Ok(());
        }
        let mut module = null_mut();
        let status = (api.obs_open_module)(
            &mut module,
            rt.paths.module.as_ptr(),
            rt.paths.data.as_ptr(),
        );
        if status != 0 || module.is_null() || !(api.obs_init_module)(module) {
            return Err(format!("OBS win-capture unavailable ({status})."));
        }
        (api.obs_post_load_modules)();
        if env::var_os("RIFT_CAPTURE_DIAGNOSTICS").is_some() {
            eprintln!("runtime=bundled verified=1 version=33.0.3 module=win-capture");
        }
        if !keep() {
            return Ok(());
        }
        let data = (api.obs_data_create)();
        if data.is_null() {
            return Err("OBS settings allocation failed.".into());
        }
        (api.obs_data_set_string)(data, c"capture_mode".as_ptr(), c"window".as_ptr());
        (api.obs_data_set_string)(data, c"window".as_ptr(), selector.as_ptr());
        (api.obs_data_set_int)(data, c"priority".as_ptr(), 2);
        (api.obs_data_set_bool)(data, c"capture_audio".as_ptr(), false);
        // Disable the compatibility option that OBS 33 enables by default.
        (api.obs_data_set_bool)(data, c"anti_cheat_hook".as_ptr(), false);
        (api.obs_data_set_bool)(data, c"capture_overlays".as_ptr(), false);
        (api.obs_data_set_bool)(data, c"capture_cursor".as_ptr(), cursor);
        (api.obs_data_set_bool)(data, c"limit_framerate".as_ptr(), true);
        session.source = (api.obs_source_create_private)(
            c"game_capture".as_ptr(),
            c"Geometry Dash".as_ptr(),
            data,
        );
        (api.obs_data_release)(data);
        let src = session.source;
        if src.is_null() {
            return Err("OBS game_capture unavailable.".into());
        }
        if !keep() {
            return Ok(());
        }
        (api.obs_set_output_source)(0, src);
        let started = Instant::now();
        while keep() {
            let ready = (api.obs_source_active)(src)
                && (api.obs_source_get_width)(src) > 0
                && (api.obs_source_get_height)(src) > 0;
            if ready && session.registered.is_none() {
                (api.obs_add_raw_video_callback)(null(), cb, ctx);
                session.registered = Some((cb, ctx));
            } else if !ready && session.registered.is_some() {
                return Err("OBS game source stopped.".into());
            } else if !ready && started.elapsed() >= Duration::from_secs(5) {
                return Err("OBS game source did not receive a frame in 5 s.".into());
            }
            thread::sleep(Duration::from_millis(10));
        }
    }
    Ok(())
}
