use std::sync::{Arc, Mutex};

/// Shared activity information shown by the editor while an inline AI request
/// is in flight. It intentionally contains no user text or API credentials.
#[derive(Debug, Clone, Default)]
pub struct Activity {
    pub processing: bool,
    pub command: String,
    pub detail: String,
}

pub type SharedActivity = Arc<Mutex<Activity>>;

pub fn set_processing(activity: &SharedActivity, command: &str, detail: &str) {
    *activity.lock().unwrap() = Activity {
        processing: true,
        command: command.to_string(),
        detail: detail.to_string(),
    };
}

pub fn clear(activity: &SharedActivity, detail: &str) {
    *activity.lock().unwrap() = Activity {
        processing: false,
        command: String::new(),
        detail: detail.to_string(),
    };
}
