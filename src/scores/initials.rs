use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Initials {
    chars: [char; 6],
    len: usize,
}

impl Default for Initials {
    fn default() -> Self {
        Self::new()
    }
}

impl Initials {
    pub const MAX_LEN: usize = 6;

    pub fn new() -> Self {
        Self {
            chars: [' '; Self::MAX_LEN],
            len: 0,
        }
    }

    pub fn from_str(s: &str) -> Self {
        let mut initials = Self::new();
        for c in s.chars().take(Self::MAX_LEN) {
            initials.push(c);
        }
        initials
    }

    pub fn push(&mut self, c: char) -> bool {
        if self.len < Self::MAX_LEN && (c.is_ascii_alphanumeric() || c == '_' || c == '-') {
            self.chars[self.len] = c.to_ascii_uppercase();
            self.len += 1;
            true
        } else {
            false
        }
    }

    pub fn pop(&mut self) -> bool {
        if self.len > 0 {
            self.len -= 1;
            self.chars[self.len] = ' ';
            true
        } else {
            false
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn as_chars(&self) -> &[char] {
        &self.chars[..self.len]
    }
}

impl fmt::Display for Initials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for &c in &self.chars[..self.len] {
            write!(f, "{}", c)?;
        }
        Ok(())
    }
}

impl Serialize for Initials {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for Initials {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Ok(Self::from_str(&s))
    }
}
