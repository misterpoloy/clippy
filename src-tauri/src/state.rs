//! Character state machine. The frontend renders whatever state the
//! backend emits; transitions are validated here so the character can
//! never end up, say, speaking before it has thought.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ClippyState {
    Idle,
    Listening,
    Thinking,
    Speaking,
}

impl ClippyState {
    pub fn as_str(&self) -> &'static str {
        match self {
            ClippyState::Idle => "idle",
            ClippyState::Listening => "listening",
            ClippyState::Thinking => "thinking",
            ClippyState::Speaking => "speaking",
        }
    }

    pub fn can_transition_to(&self, next: ClippyState) -> bool {
        use ClippyState::*;
        matches!(
            (self, next),
            (Idle, Listening)
                | (Idle, Thinking)
                | (Listening, Thinking)
                | (Listening, Idle)
                | (Thinking, Speaking)
                | (Thinking, Idle)
                | (Speaking, Idle)
                | (Speaking, Listening)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::ClippyState::*;

    #[test]
    fn happy_path() {
        assert!(Idle.can_transition_to(Listening));
        assert!(Listening.can_transition_to(Thinking));
        assert!(Thinking.can_transition_to(Speaking));
        assert!(Speaking.can_transition_to(Idle));
    }

    #[test]
    fn no_speaking_before_thinking() {
        assert!(!Idle.can_transition_to(Speaking));
        assert!(!Listening.can_transition_to(Speaking));
    }
}
