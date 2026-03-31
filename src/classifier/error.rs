use zbus::Error as ZbusError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FailureClass {
    NoReply,
    ServiceUnknown,
    Disconnected,
    PolicyBlocked,
    Other(String),
}

pub fn classify_error(err: &ZbusError) -> FailureClass {
    match err {
        ZbusError::MethodError(name, _, _) => match name.as_str() {
            "org.freedesktop.DBus.Error.NoReply" => FailureClass::NoReply,
            "org.freedesktop.DBus.Error.ServiceUnknown" | "org.freedesktop.DBus.Error.NameHasNoOwner" => FailureClass::ServiceUnknown,
            "org.freedesktop.DBus.Error.AccessDenied" => FailureClass::PolicyBlocked,
            _ => FailureClass::Other(name.to_string()),
        },
        ZbusError::InputOutput(_) | ZbusError::Address(_) => {
            FailureClass::Disconnected
        }
        _ => FailureClass::Other(err.to_string()),
    }
}
