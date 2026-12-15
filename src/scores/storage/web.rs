use crate::scores::{HighScores, ScoreEntry};
use serde::Serialize;
use std::cell::RefCell;
use std::io;

#[derive(Clone, Debug, Serialize)]
struct SavedScoreEvent {
    mode: String,
    entry: ScoreEntry,
}

thread_local! {
    static INJECTED_SCORES: RefCell<Option<HighScores>> = const { RefCell::new(None) };
    static LAST_SAVED_ENTRY: RefCell<Option<SavedScoreEvent>> = const { RefCell::new(None) };
}

pub fn set_scores_json(json: &str) -> bool {
    match serde_json::from_str::<HighScores>(json) {
        Ok(parsed) => {
            INJECTED_SCORES.with(|cell| {
                *cell.borrow_mut() = Some(parsed);
            });
            true
        }
        Err(_) => false,
    }
}

pub fn record_saved_entry(mode: &str, entry: &ScoreEntry) {
    LAST_SAVED_ENTRY.with(|cell| {
        *cell.borrow_mut() = Some(SavedScoreEvent {
            mode: mode.to_string(),
            entry: entry.clone(),
        });
    });
}

pub fn take_saved_entry_json() -> Option<String> {
    LAST_SAVED_ENTRY.with(|cell| {
        cell.borrow_mut()
            .take()
            .and_then(|event| serde_json::to_string(&event).ok())
    })
}

pub fn load() -> HighScores {
    let injected = INJECTED_SCORES.with(|cell| cell.borrow().clone());
    if let Some(scores) = injected {
        return scores;
    }
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage() {
            if let Ok(Some(content)) = storage.get_item("scores_json") {
                return serde_json::from_str(&content).unwrap_or_default();
            }
        }
    }
    HighScores::default()
}

pub fn save(scores: &HighScores) -> io::Result<()> {
    INJECTED_SCORES.with(|cell| {
        *cell.borrow_mut() = Some(scores.clone());
    });
    if let Ok(json) = serde_json::to_string_pretty(scores) {
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                let _ = storage.set_item("scores_json", &json);
            }
        }
    }
    Ok(())
}
