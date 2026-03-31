// NullBus simply routes all dbus calls to a null endpoint or returns stub data.
pub struct NullBus;

impl NullBus {
    pub fn new() -> Self {
        Self {}
    }

    pub fn setup_env() {
        unsafe {
            std::env::set_var("DBUS_SESSION_BUS_ADDRESS", "/dev/null");
        }
    }
}
