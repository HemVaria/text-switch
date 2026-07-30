use crate::activity::{self, SharedActivity};
use crate::config::{ActivationKey, Config};
use crate::expander;
use crate::matcher::Matcher;
use crate::template;
use rdev::{grab, simulate, Event, EventType, Key};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// Buffer cap: generous upper bound on trigger length. Exact-equality matching
/// means a large cap never causes false matches; this only bounds memory.
const BUFFER_CAP: usize = 2000;
const RELEASE_SETTLE_DELAY: Duration = Duration::from_millis(25);
const REPLAY_KEY_DELAY: Duration = Duration::from_millis(2);

/// True while the expander is replaying simulated keystrokes, so the hook
/// ignores its own synthetic input.
static EXPANDING: AtomicBool = AtomicBool::new(false);
/// An AI request is waiting for a response. Any typing while it is pending
/// cancels the replacement, preventing delayed text from deleting new input.
static AI_PROCESSING: AtomicBool = AtomicBool::new(false);
static AI_CANCELLED: AtomicBool = AtomicBool::new(false);

const MAX_SESSION_TURNS: usize = 4;
const MAX_SESSION_CHARS: usize = 6_000;

#[derive(Default)]
struct SessionStore {
    turns: HashMap<usize, Vec<(String, String)>>,
}

impl SessionStore {
    fn context_for(&self, window: usize) -> Vec<(String, String)> {
        let Some(turns) = self.turns.get(&window) else {
            return Vec::new();
        };

        let mut kept = Vec::new();
        let mut characters = 0;
        for turn in turns.iter().rev() {
            let turn_len = turn.0.chars().count() + turn.1.chars().count();
            if !kept.is_empty() && characters + turn_len > MAX_SESSION_CHARS {
                break;
            }
            characters += turn_len;
            kept.push(turn.clone());
        }
        kept.reverse();
        kept
    }

    fn record(&mut self, window: usize, input: String, output: String) {
        let turns = self.turns.entry(window).or_default();
        turns.push((input, output));
        if turns.len() > MAX_SESSION_TURNS {
            let excess = turns.len() - MAX_SESSION_TURNS;
            turns.drain(0..excess);
        }
    }
}

#[cfg(target_os = "windows")]
fn active_window_id() -> usize {
    use std::ffi::c_void;

    unsafe extern "system" {
        fn GetForegroundWindow() -> *mut c_void;
    }

    unsafe { GetForegroundWindow() as usize }
}

#[cfg(not(target_os = "windows"))]
fn active_window_id() -> usize {
    0
}

#[derive(Default, Clone, Copy)]
struct ModifierState {
    alt: bool,
    alt_gr: bool,
    ctrl_left: bool,
    ctrl_right: bool,
    shift_left: bool,
    shift_right: bool,
    meta_left: bool,
    meta_right: bool,
}

impl ModifierState {
    fn set(&mut self, key: Key, down: bool) {
        match key {
            Key::Alt => self.alt = down,
            Key::AltGr => self.alt_gr = down,
            Key::ControlLeft => self.ctrl_left = down,
            Key::ControlRight => self.ctrl_right = down,
            Key::ShiftLeft => self.shift_left = down,
            Key::ShiftRight => self.shift_right = down,
            Key::MetaLeft => self.meta_left = down,
            Key::MetaRight => self.meta_right = down,
            _ => {}
        }
    }

    fn any_excluding(self, key: Key) -> bool {
        (key != Key::Alt && self.alt)
            || (key != Key::AltGr && self.alt_gr)
            || (key != Key::ControlLeft && self.ctrl_left)
            || (key != Key::ControlRight && self.ctrl_right)
            || (key != Key::ShiftLeft && self.shift_left)
            || (key != Key::ShiftRight && self.shift_right)
            || (key != Key::MetaLeft && self.meta_left)
            || (key != Key::MetaRight && self.meta_right)
    }

    fn shortcut_modifier_excluding(self, key: Key) -> bool {
        (key != Key::Alt && self.alt)
            || (key != Key::AltGr && self.alt_gr)
            || (key != Key::ControlLeft && self.ctrl_left)
            || (key != Key::ControlRight && self.ctrl_right)
            || (key != Key::MetaLeft && self.meta_left)
            || (key != Key::MetaRight && self.meta_right)
    }

}

/// Shared, hot-reloadable configuration.
pub type SharedConfig = Arc<Mutex<Config>>;

/// The concrete `rdev::Key` for a preset activation key (`None` for `Custom`).
fn preset_key(a: &ActivationKey) -> Option<Key> {
    Some(match a {
        ActivationKey::RightCtrl => Key::ControlRight,
        ActivationKey::RightShift => Key::ShiftRight,
        ActivationKey::Insert => Key::Insert,
        ActivationKey::ScrollLock => Key::ScrollLock,
        ActivationKey::Pause => Key::Pause,
        ActivationKey::F9 => Key::F9,
        ActivationKey::Custom(_) => return None,
    })
}

/// Does `key` match the configured activation key? Presets compare against a
/// fixed `rdev::Key`; custom keys compare against a normalized captured name so
/// saved/manual names tolerate spaces, underscores, and case differences.
fn is_activation(a: &ActivationKey, key: Key) -> bool {
    match a {
        ActivationKey::Custom(name) => custom_key_matches(name, key),
        preset => preset_key(preset) == Some(key),
    }
}

fn custom_key_matches(name: &str, key: Key) -> bool {
    let stored = normalize_key_name(name);
    stored == normalize_key_name(&format!("{:?}", key))
        || modifier_alias_matches(&stored, key)
        || key_to_char(key, ModifierState::default()).is_some_and(|c| stored == c.to_string())
}

fn modifier_alias_matches(stored: &str, key: Key) -> bool {
    matches!(
        (stored, key),
        ("control" | "ctrl", Key::ControlLeft | Key::ControlRight)
            | ("shift", Key::ShiftLeft | Key::ShiftRight)
            | ("alt", Key::Alt | Key::AltGr)
            | ("meta" | "win" | "windows", Key::MetaLeft | Key::MetaRight)
    )
}

fn normalize_key_name(name: &str) -> String {
    let trimmed = name.trim();
    let unprefixed = if trimmed.len() >= 5 && trimmed[..5].eq_ignore_ascii_case("key::") {
        &trimmed[5..]
    } else {
        trimmed
    };

    unprefixed
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

fn is_modifier_key(key: Key) -> bool {
    matches!(
        key,
        Key::Alt
            | Key::AltGr
            | Key::ControlLeft
            | Key::ControlRight
            | Key::ShiftLeft
            | Key::ShiftRight
            | Key::MetaLeft
            | Key::MetaRight
    )
}

fn activation_press_passthrough(key: Key, modifiers: ModifierState) -> bool {
    is_modifier_key(key) || modifiers.any_excluding(key)
}

fn paste_modifier_for_activation(a: &ActivationKey) -> Key {
    if is_activation(a, Key::ControlLeft) {
        Key::ControlRight
    } else {
        Key::ControlLeft
    }
}



fn trigger_char_for_key(key: Key, modifiers: ModifierState) -> Option<char> {
    if modifiers.shortcut_modifier_excluding(key) {
        return None;
    }
    key_to_char(key, modifiers)
}

fn replay_key(key: Key) {
    thread::spawn(move || {
        EXPANDING.store(true, Ordering::SeqCst);
        thread::sleep(REPLAY_KEY_DELAY);
        let _ = simulate(&EventType::KeyPress(key));
        thread::sleep(REPLAY_KEY_DELAY);
        let _ = simulate(&EventType::KeyRelease(key));
        thread::sleep(REPLAY_KEY_DELAY);
        EXPANDING.store(false, Ordering::SeqCst);
    });
}

fn key_to_char(key: Key, modifiers: ModifierState) -> Option<char> {
    use Key::*;
    let is_shifted = modifiers.shift_left || modifiers.shift_right;
    Some(match key {
        KeyA => if is_shifted { 'A' } else { 'a' },
        KeyB => if is_shifted { 'B' } else { 'b' },
        KeyC => if is_shifted { 'C' } else { 'c' },
        KeyD => if is_shifted { 'D' } else { 'd' },
        KeyE => if is_shifted { 'E' } else { 'e' },
        KeyF => if is_shifted { 'F' } else { 'f' },
        KeyG => if is_shifted { 'G' } else { 'g' },
        KeyH => if is_shifted { 'H' } else { 'h' },
        KeyI => if is_shifted { 'I' } else { 'i' },
        KeyJ => if is_shifted { 'J' } else { 'j' },
        KeyK => if is_shifted { 'K' } else { 'k' },
        KeyL => if is_shifted { 'L' } else { 'l' },
        KeyM => if is_shifted { 'M' } else { 'm' },
        KeyN => if is_shifted { 'N' } else { 'n' },
        KeyO => if is_shifted { 'O' } else { 'o' },
        KeyP => if is_shifted { 'P' } else { 'p' },
        KeyQ => if is_shifted { 'Q' } else { 'q' },
        KeyR => if is_shifted { 'R' } else { 'r' },
        KeyS => if is_shifted { 'S' } else { 's' },
        KeyT => if is_shifted { 'T' } else { 't' },
        KeyU => if is_shifted { 'U' } else { 'u' },
        KeyV => if is_shifted { 'V' } else { 'v' },
        KeyW => if is_shifted { 'W' } else { 'w' },
        KeyX => if is_shifted { 'X' } else { 'x' },
        KeyY => if is_shifted { 'Y' } else { 'y' },
        KeyZ => if is_shifted { 'Z' } else { 'z' },
        Num0 => if is_shifted { ')' } else { '0' },
        Num1 => if is_shifted { '!' } else { '1' },
        Num2 => if is_shifted { '@' } else { '2' },
        Num3 => if is_shifted { '#' } else { '3' },
        Num4 => if is_shifted { '$' } else { '4' },
        Num5 => if is_shifted { '%' } else { '5' },
        Num6 => if is_shifted { '^' } else { '6' },
        Num7 => if is_shifted { '&' } else { '7' },
        Num8 => if is_shifted { '*' } else { '8' },
        Num9 => if is_shifted { '(' } else { '9' },
        Space => ' ',
        Comma => if is_shifted { '<' } else { ',' },
        Dot => if is_shifted { '>' } else { '.' },
        Slash => if is_shifted { '?' } else { '/' },
        SemiColon => if is_shifted { ':' } else { ';' },
        Quote => if is_shifted { '"' } else { '\'' },
        Minus => if is_shifted { '_' } else { '-' },
        Equal => if is_shifted { '+' } else { '=' },
        BackQuote => if is_shifted { '~' } else { '`' },
        LeftBracket => if is_shifted { '{' } else { '[' },
        RightBracket => if is_shifted { '}' } else { ']' },
        BackSlash | IntlBackslash => if is_shifted { '|' } else { '\\' },
        Return => '\n',
        Tab => '\t',
        _ => return None,
    })
}

/// Install the global keyboard hook and run its message loop.
/// This blocks the calling thread; run it on a dedicated thread.
/// Exits the process if the hook cannot be installed (the app is useless without it).
pub fn run(config: SharedConfig, activity: SharedActivity) {
    // `grab` requires an `Fn` callback, so we use a RefCell for interior
    // mutability of the matcher. The callback always runs on this one thread.
    let matcher = RefCell::new(Matcher::new(BUFFER_CAP));
    let modifiers = RefCell::new(ModifierState::default());
    let activation_down = RefCell::new(false);
    let activation_chorded = RefCell::new(false);
    let activation_passthrough_down = RefCell::new(true);
    let sessions = Arc::new(Mutex::new(SessionStore::default()));

    let callback = move |event: Event| -> Option<Event> {
        // Pass synthetic keystrokes from the expander straight through.
        if EXPANDING.load(Ordering::SeqCst) {
            return Some(event);
        }

        // A result is only safe to replace when the user has left the original
        // text untouched. Let normal input through, but cancel the delayed
        // replacement on the first non-modifier keypress.
        if AI_PROCESSING.load(Ordering::SeqCst) {
            if let EventType::KeyPress(key) = event.event_type {
                if !is_modifier_key(key) {
                    AI_CANCELLED.store(true, Ordering::SeqCst);
                }
            }
            return Some(event);
        }

        match event.event_type {
            EventType::KeyPress(key) => modifiers.borrow_mut().set(key, true),
            EventType::KeyRelease(key) => modifiers.borrow_mut().set(key, false),
            _ => {}
        }

        // The activation key is configurable and hot-reloadable, so read it
        // fresh for each event (an uncontended lock is cheap, and key events
        // are infrequent compared to the lock cost).
        let activation = config.lock().unwrap().activation.clone();
        let mut activation_release_was_chorded = false;
        let mut activation_release_passthrough = true;

        match event.event_type {
            EventType::KeyPress(key) if is_activation(&activation, key) => {
                *activation_down.borrow_mut() = true;
                *activation_chorded.borrow_mut() = modifiers.borrow().any_excluding(key);
                *activation_passthrough_down.borrow_mut() =
                    activation_press_passthrough(key, *modifiers.borrow());
            }
            EventType::KeyRelease(key) if is_activation(&activation, key) => {
                activation_release_was_chorded =
                    *activation_chorded.borrow() || modifiers.borrow().any_excluding(key);
                activation_release_passthrough = *activation_passthrough_down.borrow();
                *activation_down.borrow_mut() = false;
                *activation_chorded.borrow_mut() = false;
                *activation_passthrough_down.borrow_mut() = true;
            }
            EventType::KeyPress(_) | EventType::KeyRelease(_) if *activation_down.borrow() => {
                *activation_chorded.borrow_mut() = true;
            }
            _ => {}
        }

        match event.event_type {
            // Activation: tap the configured key to expand the just-typed keyword.
            //
            // We act on *release*, not press, so a modifier activation key (e.g.
            // Right Ctrl / Right Shift) is no longer held when the expander
            // replays Backspace / Ctrl+V. A held modifier would turn those
            // Backspaces into Ctrl/Shift+Backspace and corrupt the deletion.
            // Non-modifier activation taps are deferred: if there is no match,
            // we replay the key so normal F-key/Insert/etc. behavior survives.
            EventType::KeyRelease(key) if is_activation(&activation, key) => {
                if activation_release_was_chorded {
                    return activation_release_passthrough.then_some(event);
                }

                // 1. Check static match
                let matched_static = {
                    let cfg = config.lock().unwrap();
                    let m = matcher.borrow();
                    m.check(&cfg.map).map(|trigger| {
                        let text = cfg.map.get(&trigger).cloned().unwrap_or_default();
                        (trigger.chars().count(), text)
                    })
                };

                // 2. Check AI @ command match if no static match
                let matched_ai = if matched_static.is_none() {
                    let cfg = config.lock().unwrap();
                    let m = matcher.borrow();
                    m.check_ai_command(&cfg.custom_commands).map(|(target, cmd, trigger_len)| {
                        (target, cmd, trigger_len, cfg.gemini_api_key.clone(), cfg.model.clone(), cfg.custom_commands.clone())
                    })
                } else {
                    None
                };

                matcher.borrow_mut().reset();

                if let Some((trigger_len, text)) = matched_static {
                    let paste_modifier = paste_modifier_for_activation(&activation);
                    let resolved = template::resolve(&text);
                    EXPANDING.store(true, Ordering::SeqCst);
                    thread::spawn(move || {
                        thread::sleep(RELEASE_SETTLE_DELAY);
                        expander::expand(
                            trigger_len,
                            &resolved.text,
                            paste_modifier,
                            resolved.cursor_backtrack,
                        );
                        EXPANDING.store(false, Ordering::SeqCst);
                    });
                } else if let Some((target_text, cmd, trigger_len, api_key, model, custom_cmds)) = matched_ai {
                    let paste_modifier = paste_modifier_for_activation(&activation);
                    let window = active_window_id();
                    let context = sessions.lock().unwrap().context_for(window);
                    let session_store = sessions.clone();
                    let activity = activity.clone();
                    AI_CANCELLED.store(false, Ordering::SeqCst);
                    AI_PROCESSING.store(true, Ordering::SeqCst);
                    activity::set_processing(&activity, &cmd, "Preparing AI request… press any key to cancel");
                    thread::spawn(move || {
                        thread::sleep(RELEASE_SETTLE_DELAY);
                        activity::set_processing(&activity, &cmd, "Writing with Gemini… press any key to cancel");
                        let (result_text, log_msg) = crate::ai::transform_with_context(
                            &target_text,
                            &cmd,
                            &api_key,
                            &model,
                            &custom_cmds,
                            &context,
                        );
                        AI_PROCESSING.store(false, Ordering::SeqCst);

                        if AI_CANCELLED.load(Ordering::SeqCst) {
                            activity::clear(&activity, "AI replacement cancelled because you kept typing.");
                            return;
                        }
                        if active_window_id() != window {
                            activity::clear(&activity, "AI result skipped because the active window changed.");
                            return;
                        }

                        session_store.lock().unwrap().record(
                            window,
                            target_text,
                            result_text.clone(),
                        );
                        activity::set_processing(&activity, &cmd, "Replacing text…");
                        EXPANDING.store(true, Ordering::SeqCst);
                        expander::expand(trigger_len, &result_text, paste_modifier, 0);
                        EXPANDING.store(false, Ordering::SeqCst);
                        let detail = if log_msg.contains("Offline Fallback") {
                            "Done with offline fallback."
                        } else {
                            "AI replacement complete."
                        };
                        activity::clear(&activity, detail);
                    });
                } else if !activation_release_passthrough {
                    replay_key(key);
                }
                activation_release_passthrough.then_some(event)
            }

            // Activation key press: leave the buffer intact (expansion happens on
            // release). Modifier activations pass through so Ctrl+A/Ctrl+Z/etc.
            // remain real shortcuts. Non-modifier activations are deferred and
            // replayed on release only when no expansion happens.
            EventType::KeyPress(key) if is_activation(&activation, key) => {
                (*activation_passthrough_down.borrow()).then_some(event)
            }

            EventType::KeyPress(Key::Backspace) => {
                if modifiers.borrow().any_excluding(Key::Backspace) {
                    matcher.borrow_mut().reset();
                } else {
                    matcher.borrow_mut().backspace();
                }
                Some(event)
            }

            EventType::KeyPress(key) => {
                // Modifier keys (Shift, Ctrl, Alt, Meta) must NOT reset the
                // buffer — they are state keys, not character keys. Without
                // this guard, pressing Shift to type '@' wipes everything
                // the user typed before it.
                if !is_modifier_key(key) {
                    match trigger_char_for_key(key, *modifiers.borrow()) {
                        Some(c) => matcher.borrow_mut().push_char(c),
                        None => matcher.borrow_mut().reset(),
                    }
                }
                Some(event)
            }

            _ => Some(event),
        }
    };

    if let Err(e) = grab(callback) {
        eprintln!("FATAL: could not install keyboard hook: {:?}", e);
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_activation_matches_captured_name() {
        assert!(is_activation(
            &ActivationKey::Custom("F10".into()),
            Key::F10
        ));
        assert!(is_activation(
            &ActivationKey::Custom("ControlRight".into()),
            Key::ControlRight
        ));
    }

    #[test]
    fn custom_activation_tolerates_manual_name_variants() {
        assert!(is_activation(
            &ActivationKey::Custom("Control Right".into()),
            Key::ControlRight
        ));
        assert!(is_activation(
            &ActivationKey::Custom("Control".into()),
            Key::ControlLeft
        ));
        assert!(is_activation(
            &ActivationKey::Custom("Ctrl".into()),
            Key::ControlRight
        ));
        assert!(is_activation(
            &ActivationKey::Custom("key::f10".into()),
            Key::F10
        ));
        assert!(is_activation(&ActivationKey::Custom("a".into()), Key::KeyA));
        assert!(is_activation(&ActivationKey::Custom("1".into()), Key::Num1));
    }

    #[test]
    fn non_modifier_activation_is_deferred_when_pressed_alone() {
        assert!(!activation_press_passthrough(
            Key::F10,
            ModifierState::default()
        ));
        assert!(!activation_press_passthrough(
            Key::Insert,
            ModifierState::default()
        ));
    }

    #[test]
    fn modifier_activation_passes_through_for_shortcuts() {
        assert!(activation_press_passthrough(
            Key::ControlLeft,
            ModifierState::default()
        ));
        assert!(activation_press_passthrough(
            Key::ShiftLeft,
            ModifierState::default()
        ));
    }

    #[test]
    fn non_modifier_activation_passes_through_when_chorded() {
        let mut modifiers = ModifierState::default();
        modifiers.set(Key::ControlLeft, true);
        assert!(activation_press_passthrough(Key::F9, modifiers));
    }

    #[test]
    fn shifted_letters_record_uppercase() {
        let mut modifiers = ModifierState::default();
        modifiers.set(Key::ShiftLeft, true);
        assert_eq!(trigger_char_for_key(Key::KeyC, modifiers), Some('C'));
    }

    #[test]
    fn unshifted_letters_record_lowercase() {
        let modifiers = ModifierState::default();
        assert_eq!(trigger_char_for_key(Key::KeyC, modifiers), Some('c'));
    }

    #[test]
    fn shortcut_chords_do_not_record_trigger_chars() {
        let mut modifiers = ModifierState::default();
        modifiers.set(Key::ControlLeft, true);
        assert_eq!(trigger_char_for_key(Key::KeyC, modifiers), None);
    }

    #[test]
    fn shifted_digit_2_produces_at_symbol() {
        let mut modifiers = ModifierState::default();
        modifiers.set(Key::ShiftLeft, true);
        assert_eq!(trigger_char_for_key(Key::Num2, modifiers), Some('@'));
    }

    #[test]
    fn shifted_digit_1_produces_exclamation() {
        let mut modifiers = ModifierState::default();
        modifiers.set(Key::ShiftLeft, true);
        assert_eq!(trigger_char_for_key(Key::Num1, modifiers), Some('!'));
    }

    #[test]
    fn additional_programming_symbols_are_preserved() {
        let mut shifted = ModifierState::default();
        shifted.set(Key::ShiftLeft, true);
        assert_eq!(trigger_char_for_key(Key::LeftBracket, shifted), Some('{'));
        assert_eq!(trigger_char_for_key(Key::BackQuote, shifted), Some('~'));
        assert_eq!(
            trigger_char_for_key(Key::BackSlash, ModifierState::default()),
            Some('\\')
        );
        assert_eq!(
            trigger_char_for_key(Key::Return, ModifierState::default()),
            Some('\n')
        );
    }

    #[test]
    fn sessions_keep_the_latest_four_turns_per_window() {
        let mut sessions = SessionStore::default();
        for index in 0..5 {
            sessions.record(42, format!("input-{index}"), format!("output-{index}"));
        }

        let context = sessions.context_for(42);
        assert_eq!(context.len(), 4);
        assert_eq!(context.first().unwrap().0, "input-1");
        assert_eq!(context.last().unwrap().1, "output-4");
        assert!(sessions.context_for(7).is_empty());
    }

    #[test]
    fn left_ctrl_activation_pastes_with_right_ctrl() {
        assert_eq!(
            paste_modifier_for_activation(&ActivationKey::Custom("ControlLeft".into())),
            Key::ControlRight
        );
        assert_eq!(
            paste_modifier_for_activation(&ActivationKey::RightCtrl),
            Key::ControlLeft
        );
    }
}
