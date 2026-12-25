//! Turns the bytes from the terminal into keys.

#[derive(Debug, PartialEq)]
pub enum Key {
    Left,
    Right,
    Up,
    Down,
    /// Shift and tab.
    BackTab,
    Char(u8),
}

/// Splits what the terminal sent into keys. Special keys start with ESC [ or ESC O, and end
/// with a letter or ~. The ones the app does not use are skipped.
pub fn parse_keys(mut bytes: &[u8]) -> Vec<Key> {
    let mut keys = Vec::new();
    while let Some((&first, rest)) = bytes.split_first() {
        bytes = rest;
        if first != 0x1b {
            keys.push(Key::Char(first));
        } else if let [b'[' | b'O', code @ ..] = rest {
            let end = code.iter().position(|byte| (0x40..=0x7e).contains(byte));
            match end.map(|end| code[end]) {
                Some(b'A') => keys.push(Key::Up),
                Some(b'B') => keys.push(Key::Down),
                Some(b'C') => keys.push(Key::Right),
                Some(b'D') => keys.push(Key::Left),
                Some(b'Z') => keys.push(Key::BackTab),
                _ => {}
            }
            bytes = &code[end.map_or(code.len(), |end| end + 1)..];
        }
    }
    keys
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_real_arrow_keys_are_arrows() {
        assert_eq!(parse_keys(b"\x1b[C\x1bOD"), [Key::Right, Key::Left]);
        assert_eq!(parse_keys(b"C"), [Key::Char(b'C')]);
        assert_eq!(parse_keys(b"\x1b[5~q"), [Key::Char(b'q')]);
    }
}
