#[cfg(not(target_os = "android"))]
use crate::utils::constant::PACKAGE_IDENTIFIER;

use std::{path::PathBuf, sync::OnceLock};

pub static CONFIG_LOCAL_DIR: OnceLock<PathBuf> = OnceLock::new();

#[cfg(target_os = "android")]
pub mod android_path {
    use std::path::PathBuf;
    use jni::objects::{JString, JObject};
    fn with_env<T>(f: impl FnOnce(&mut jni::JNIEnv) -> Result<T, String>) -> Result<T, String> {
        let ctx = ndk_context::android_context();
        let vm = unsafe { jni::JavaVM::from_raw(ctx.vm().cast()) }
            .map_err(|e| format!("Lifecycle run android env vm from raw is failed! {e}"))?; 
        if let Ok(mut env) = vm.get_env() {
            return f(&mut env);
        }
        let mut env = vm.attach_current_thread().map_err(|e| format!("Lifecycle run android env attach thread is failed! {e}"))?;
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
                .map_err(|e| format!("Lifecycle run android get absolute path cast is failed! {e}"))?;
            let jstr: JString = jstr.into();
            let path: String = env
                .get_string(&jstr)
                .map_err(|e| format!("Lifecycle run android file path get string is failed! {e}"))?
                .into();
            Ok(PathBuf::from(path))
        })
    }
}
pub fn set_config_local_dir() -> Option<()> {
    #[cfg(target_os = "ios")]
    CONFIG_LOCAL_DIR.set(
        PathBuf::from(std::env::var("HOME").ok()?)
            .join("Library")
            .join("Application Support")
            .join(PACKAGE_IDENTIFIER)
            .join("files"),
    ).ok()?;
    #[cfg(target_os = "android")]
    CONFIG_LOCAL_DIR.set(
        android_path::files_dir().ok()?
    ).ok()?;
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    CONFIG_LOCAL_DIR
        .set(
            dirs::data_local_dir()?
                .join(PACKAGE_IDENTIFIER)
                .join("files"),
        )
        .ok()?;
    Some(())
}
