use arboard::Clipboard;

/// A template after resolving its dynamic values. `cursor_backtrack` is the
/// number of characters the expander must move left after paste so `{cursor}`
/// behaves like a real insertion point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedTemplate {
    pub text: String,
    pub cursor_backtrack: usize,
}

/// Resolve the dynamic values supported by saved snippets.
///
/// `{date}` and `{time}` use the local Windows clock, `{clipboard}` uses the
/// current text clipboard when available, and `{cursor}` is removed while its
/// location is retained for the expander to restore the caret afterwards.
pub fn resolve(template: &str) -> ResolvedTemplate {
    let (date, time) = if template.contains("{date}") || template.contains("{time}") {
        local_date_and_time()
    } else {
        (String::new(), String::new())
    };
    // Opening the Windows clipboard can briefly contend with other apps. Only
    // acquire it when the saved template explicitly requests its contents.
    let clipboard = if template.contains("{clipboard}") {
        Clipboard::new()
            .and_then(|mut value| value.get_text())
            .unwrap_or_default()
    } else {
        String::new()
    };

    let values = [
        ("{date}", date.as_str()),
        ("{time}", time.as_str()),
        ("{clipboard}", clipboard.as_str()),
    ];

    let mut text = template.to_string();
    for (token, value) in values {
        text = text.replace(token, value);
    }

    let cursor_backtrack = text
        .find("{cursor}")
        .map(|index| text[index + "{cursor}".len()..].replace("{cursor}", "").chars().count())
        .unwrap_or(0);
    text = text.replace("{cursor}", "");

    ResolvedTemplate {
        text,
        cursor_backtrack,
    }
}

#[cfg(target_os = "windows")]
fn local_date_and_time() -> (String, String) {
    #[repr(C)]
    struct SystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }

    unsafe extern "system" {
        fn GetLocalTime(system_time: *mut SystemTime);
    }

    let mut value = SystemTime {
        year: 0,
        month: 0,
        day_of_week: 0,
        day: 0,
        hour: 0,
        minute: 0,
        second: 0,
        milliseconds: 0,
    };
    unsafe { GetLocalTime(&mut value) };
    (
        format!("{:04}-{:02}-{:02}", value.year, value.month, value.day),
        format!("{:02}:{:02}", value.hour, value.minute),
    )
}

#[cfg(not(target_os = "windows"))]
fn local_date_and_time() -> (String, String) {
    // The desktop product targets Windows. Keep a stable, dependency-free
    // fallback for tests and non-Windows builds.
    ("1970-01-01".to_string(), "00:00".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_cursor_and_tracks_its_position() {
        let resolved = resolve("Hello {cursor}world");
        assert_eq!(resolved.text, "Hello world");
        assert_eq!(resolved.cursor_backtrack, 5);
    }

    #[test]
    fn leaves_templates_without_cursor_at_the_end() {
        let resolved = resolve("Hello");
        assert_eq!(resolved.text, "Hello");
        assert_eq!(resolved.cursor_backtrack, 0);
    }
}
