#[cfg(not(target_os = "android"))]
use crate::utils::constant::PACKAGE_IDENTIFIER;

use std::{path::PathBuf, sync::OnceLock};

pub static CONFIG_LOCAL_DIR: OnceLock<PathBuf> = OnceLock::new();

#[cfg(target_os = "android")]
mod android_path {
    use jni::objects::{JObject, JString};
    use std::ffi::{CString, c_char, c_int, c_void};
    use std::path::PathBuf;
    fn with_env<T>(f: impl FnOnce(&mut jni::JNIEnv) -> Result<T, String>) -> Result<T, String> {
        let ctx = ndk_context::android_context();
        let vm = unsafe { jni::JavaVM::from_raw(ctx.vm().cast()) }
            .map_err(|e| format!("Lifecycle run android env vm from raw is failed! {e}"))?;
        if let Ok(mut env) = vm.get_env() {
            return f(&mut env);
        }
        let mut env = vm
            .attach_current_thread()
            .map_err(|e| format!("Lifecycle run android env attach thread is failed! {e}"))?;
        f(&mut env)
    }
    fn context() -> Result<JObject<'static>, String> {
        let ptr = ndk_context::android_context().context();
        if ptr.is_null() {
            return Err("Lifecycle run android context is not initialized! ".into());
        }
        Ok(unsafe { JObject::from_raw(ptr.cast()) })
    }
    pub fn files_dir() -> Result<PathBuf, String> {
        let ctx = context()?;
        with_env(|env| {
            let file = env
                .call_method(&ctx, "getFilesDir", "()Ljava/io/File;", &[])
                .map_err(|e| format!("Lifecycle run android get files dir is failed! {e}"))?
                .l()
                .map_err(|e| format!("Lifecycle run android get files dir cast is failed! {e}"))?;
            let jstr = env
                .call_method(&file, "getAbsolutePath", "()Ljava/lang/String;", &[])
                .map_err(|e| format!("Lifecycle run android get absolute path is failed! {e}"))?
                .l()
                .map_err(|e| {
                    format!("Lifecycle run android get absolute path cast is failed! {e}")
                })?;
            let jstr: JString = jstr.into();
            let path: String = env
                .get_string(&jstr)
                .map_err(|e| format!("Lifecycle run android file path get string is failed! {e}"))?
                .into();
            Ok(PathBuf::from(path))
        })
    }
    #[link(name = "android")]
    unsafe extern "C" {
        fn AAssetManager_fromJava(
            env: *mut jni::sys::JNIEnv,
            asset_manager: jni::sys::jobject,
        ) -> *mut c_void;
        fn AAssetManager_open(
            mgr: *mut c_void,
            filename: *const c_char,
            mode: c_int,
        ) -> *mut c_void;
        fn AAsset_getLength64(asset: *mut c_void) -> i64;
        fn AAsset_read(asset: *mut c_void, buf: *mut u8, count: usize) -> c_int;
        fn AAsset_close(asset: *mut c_void);
    }
    static ASSET_MGR: OnceLock<usize> = OnceLock::new();
    pub fn load_asset(name: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let mgr = asset_manager()?;
        let cname = CString::new(name)
            .map_err(|_| "Lifecycle run failed in get Asset File name not valid!")?;
        unsafe {
            // 2 -> AASSET_MODE_STREAMING
            let asset = AAssetManager_open(mgr, cname.as_ptr(), 2);
            if asset.is_null() {
                return Err("Lifecycle run failed in asset dir has no file name!".into());
            }
            let hinted = AAsset_getLength64(asset);
            let mut out = Vec::with_capacity(if hinted > 0 { hinted as usize } else { 1 << 24 });
            let mut chunk = vec![0u8, 1 << 20];
            loop {
                let n = AAsset_read(asset, chunk.as_mut_ptr(), chunk.len());
                if n < 0 {
                    AAsset_close(asset);
                    return Err("Lifecycle run failed in Asset read file name is failed!".into());
                } else if (n == 0) {
                    break;
                } else {
                    out.extend_from_slice(&chunk[..n as usize]);
                }
            }
            AAsset_close(asset);
            Ok(out);
        }
    }
    fn asset_manager() -> Result<*mut c_void, Box<dyn std::error::Error>> {
        if let Some(p) = ASSET_MGR.get() {
            return Ok(*p as *mut c_void);
        }
        let ctx = ndk_context::android_context();
        let vm = unsafe { jni::JavaVM::from_raw(ctx.vm().cast()) }.map_err(|e| {
            format!(
                "Lifecycle run falied in get JavaVM when get asset file: {}",
                e
            )
        })?;
        let ptr = if let Ok(mut env) = vm.get_env() {
            obtain(&mut env)?
        } else {
            let guard = vm.attach_current_thread().map_err(|e| {
                format!(
                    "Lifecycle run falied in attach current thread when get asset file: {}",
                    e
                )
            })?;
            obtain(&mut guard)?
        };
        ASSET_MGR.set(ptr as usize).unwrap();
        Ok(ptr)
    }
    fn obtain(env: &mut jni::JNIEnv) -> Result<*mut c_void, Box<dyn std::error::Error>> {
        let ctx = ndk_context::android_context();
        let context = unsafe { jni::JavaVM::from_raw(ctx.context().cast()) };
        let am = env
            .call_method(
                &context,
                "getAssets",
                "()Landroid/content/res/AssetManager;",
                &[],
            )
            .and_then(|v| v.l())
            .map_err(|e| format!("Lifecycle run failed in context get assets function: {}", e))?;
        let ptr = unsafe { AAssetManager_fromJava(env.get_raw(), am.as_raw()) };
        if ptr.is_null() {
            return Err("Lifecycle run failed in AAssetManager fromJava return null");
        }
        Ok(ptr)
    }
}
pub fn set_config_local_dir() -> Result<(), Box<dyn std::error::Error>> {
    if CONFIG_LOCAL_DIR.get().is_some() {
        return Ok(());
    }
    #[cfg(target_os = "ios")]
    CONFIG_LOCAL_DIR
        .set(
            PathBuf::from(std::env::var("HOME")?)
                .join("Library")
                .join("Application Support")
                .join(PACKAGE_IDENTIFIER)
                .join("files"),
        )
        .unwrap();
    #[cfg(target_os = "android")]
    CONFIG_LOCAL_DIR.set(android_path::files_dir()?).unwrap();
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    CONFIG_LOCAL_DIR
        .set(
            dirs::data_local_dir()
                .ok_or("Lifecycle run failed to read local dir in desktop!")?
                .join(PACKAGE_IDENTIFIER)
                .join("files"),
        )
        .unwrap();
    Ok(())
}

pub fn get_enc_rrs_file(name: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    #[cfg(target_os = "android")]
    return android_path::load_asset(name);
    #[cfg(target_os = "ios")]
    return Ok(if let Ok(exe) = std::env::current_dir() {
        std::fs::read(exe.to_path_buf().join(name))?
    } else {
        return Err("Lifecycle run failed get ios current dir is failed!".into());
    });
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        #[cfg(target_os = "macos")]
        return Ok(if let Ok(exe) = std::env::current_dir() {
            if let Some(parent) = exe.to_path_buf().parent() {
                std::fs::read(parent.join("Resources"))?
            } else {
                return Err("Lifecycle run failed get macos current parent dir is failed!".into());
            }
        } else {
            return Err("Lifecycle run failed get macos current dir is failed!".into());
        });
        #[cfg(not(target_os = "macos"))]
        return Ok(if let Ok(exe) = std::env::current_dir() {
            std::fs::read(exe.to_path_buf().join(name))?
        } else {
            return Err("Lifecycle run failed get desktop current dir is failed!".into());
        });
    }
}
