use crate::classifier::error::FailureClass;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouteAction {
    RedirectToStub,
    RouteToNull,
    RetryWithBackoff,
    PassThrough,
}

pub fn decide_action(failure: &FailureClass) -> RouteAction {
    match failure {
        FailureClass::ServiceUnknown => RouteAction::RedirectToStub,
        FailureClass::Disconnected => RouteAction::RouteToNull,
        FailureClass::NoReply => RouteAction::RetryWithBackoff,
        _ => RouteAction::PassThrough,
    }
}
