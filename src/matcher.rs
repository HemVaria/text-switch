use std::collections::HashMap;

/// Tracks the most recently typed characters and detects when they exactly
/// equal a known trigger. Separator keys (Enter/Tab/Space) reset it via the
/// caller; this struct only models the character buffer + lookup.
pub struct Matcher {
    buffer: String,
    cap: usize,
}

impl Matcher {
    /// `cap` bounds the buffer length (memory guard). It only needs to be
    /// >= the longest trigger; matching is exact-equality so a larger cap
    /// never causes false matches.
    pub fn new(cap: usize) -> Self {
        Self {
            buffer: String::new(),
            cap,
        }
    }

    /// Record one typed printable character.
    pub fn push_char(&mut self, c: char) {
        self.buffer.push(c);
        let count = self.buffer.chars().count();
        if count > self.cap {
            let skip = count - self.cap;
            self.buffer = self.buffer.chars().skip(skip).collect();
        }
    }

    /// Handle a Backspace keypress.
    pub fn backspace(&mut self) {
        self.buffer.pop();
    }

    /// Clear the buffer (called on separators and after an expansion).
    pub fn reset(&mut self) {
        self.buffer.clear();
    }

    /// If the current buffer exactly equals a known trigger (case-insensitive
    /// for letters), return that trigger string; otherwise None.
    pub fn check(&self, map: &HashMap<String, String>) -> Option<String> {
        // Fast path: exact match (handles lowercase-only triggers typed lowercase).
        if map.contains_key(&self.buffer) {
            return Some(self.buffer.clone());
        }
        // Case-insensitive fallback: user may have typed with Shift held.
        let lower = self.buffer.to_lowercase();
        if map.contains_key(&lower) {
            Some(lower)
        } else {
            None
        }
    }

    pub fn buffer(&self) -> &str {
        &self.buffer
    }

    /// Check if the buffer ends with an @command trigger (e.g. "i has completed the task @fix").
    /// Returns Some((target_text, command_trigger, full_trigger_len)).
    pub fn check_ai_command(
        &self,
        custom_commands: &HashMap<String, String>,
    ) -> Option<(String, String, usize)> {
        let trimmed = self.buffer.trim_end();
        if trimmed.is_empty() {
            return None;
        }

        let mut words = trimmed.split_whitespace();
        let last_word = words.next_back()?;

        if !last_word.starts_with('@') {
            return None;
        }

        let lower_cmd = last_word.to_lowercase();
        let default_prompts = crate::ai::get_default_prompts();

        if default_prompts.contains_key(lower_cmd.as_str()) || custom_commands.contains_key(&lower_cmd) {
            let target_text = trimmed[..trimmed.len() - last_word.len()].trim().to_string();
            let trigger_len = self.buffer.chars().count();
            return Some((target_text, lower_cmd, trigger_len));
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map_with(triggers: &[(&str, &str)]) -> HashMap<String, String> {
        triggers
            .iter()
            .map(|(t, r)| (t.to_string(), r.to_string()))
            .collect()
    }

    #[test]
    fn matches_exact_trigger() {
        let map = map_with(&[("cli", "X")]);
        let mut m = Matcher::new(8);
        for c in "cli".chars() {
            m.push_char(c);
        }
        assert_eq!(m.check(&map), Some("cli".to_string()));
    }

    #[test]
    fn no_match_when_buffer_differs() {
        let map = map_with(&[("cli", "X")]);
        let mut m = Matcher::new(8);
        for c in "cl".chars() {
            m.push_char(c);
        }
        assert_eq!(m.check(&map), None);
    }

    #[test]
    fn longer_word_containing_trigger_does_not_match() {
        // exact-equality: "specli" must NOT fire "cli"
        let map = map_with(&[("cli", "X")]);
        let mut m = Matcher::new(8);
        for c in "specli".chars() {
            m.push_char(c);
        }
        assert_eq!(m.check(&map), None);
    }

    #[test]
    fn backspace_removes_last_char() {
        let map = map_with(&[("cli", "X")]);
        let mut m = Matcher::new(8);
        for c in "clix".chars() {
            m.push_char(c);
        }
        m.backspace();
        assert_eq!(m.check(&map), Some("cli".to_string()));
    }

    #[test]
    fn reset_clears_buffer() {
        let map = map_with(&[("cli", "X")]);
        let mut m = Matcher::new(8);
        for c in "cli".chars() {
            m.push_char(c);
        }
        m.reset();
        assert_eq!(m.check(&map), None);
    }

    #[test]
    fn buffer_is_capped() {
        // cap = 3, type 5 chars; only the last 3 are retained.
        let map = map_with(&[("cde", "X")]);
        let mut m = Matcher::new(3);
        for c in "abcde".chars() {
            m.push_char(c);
        }
        assert_eq!(m.check(&map), Some("cde".to_string()));
    }
}
