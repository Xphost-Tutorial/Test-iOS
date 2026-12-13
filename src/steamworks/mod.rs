#[cfg(all(
    feature = "enable-desktop",
    feature = "enable-steamworks",
    any(
        all(target_os = "windows", target_arch = "x86_64"),
        all(
            target_os = "macos",
            any(target_arch = "aarch64", target_arch = "x86_64")
        ),
        all(target_os = "linux", target_arch = "x86_64"),
    )
))]
pub mod steamworks {
    use std::sync::OnceLock;
    use steamworks::prelude::*;
    pub static STEAM_CLIENT: OnceLock<Client> = OnceLock::new();
    pub fn init() -> Result<(), Box<dyn std::error::Error>> {
        let _ = STEAM_CLIENT.set(Client::init()?);
        Ok(())
    }
    pub fn unlock_achievement(name: &str) -> Result<(), Box<dyn std::error::Error>> {
        let client = STEAM_CLIENT
            .get()
            .ok_or::<String>("STEAM CLIENT is not initialized!".into())?;
        let user_stats = client.user_stats();
        let _ = user_stats.achievement(name).set();
        let _ = user_stats.store_stats();
        Ok(())
    }
}
#[cfg(not(all(
    feature = "enable-desktop",
    feature = "enable-steamworks",
    any(
        all(target_os = "windows", target_arch = "x86_64"),
        all(
            target_os = "macos",
            any(target_arch = "aarch64", target_arch = "x86_64")
        ),
        all(target_os = "linux", target_arch = "x86_64"),
    )
)))]
pub mod steamworks {
    #[allow(unused)]
    pub fn init() -> Result<(), ()> {
        Ok(())
    }
    #[allow(unused)]
    #[allow(unused_variables)]
    pub fn unlock_achievement(name: &str) -> Result<(), ()> {
        Ok(())
    }
}
