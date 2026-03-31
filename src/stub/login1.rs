use zbus::interface;
use zbus::zvariant::Fd;

pub struct LoginManagerStub;

#[interface(name = "org.freedesktop.login1.Manager")]
impl LoginManagerStub {
    #[zbus(name = "CanSuspend")]
    async fn can_suspend(&self) -> &'static str {
        "no"
    }

    #[zbus(name = "CanPowerOff")]
    async fn can_power_off(&self) -> &'static str {
        "no"
    }

    #[zbus(name = "Inhibit")]
    async fn inhibit(&self, _what: &str, _who: &str, _why: &str, _mode: &str) -> zbus::fdo::Result<Fd<'_>> {
        // Return a dummy fd or error as needed, but returning an error is often sufficient for a stub
        Err(zbus::fdo::Error::NotSupported("Stubbed out".into()))
    }
}
