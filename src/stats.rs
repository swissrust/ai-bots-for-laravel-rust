//! Which AI bots came by, counted by day.
//!
//! Each process writes its own file, `storage/ai-bots/<day>.<process>.json`, so several servers
//! and workers on one machine never write over each other. A day's statistics are the sum of its
//! files.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// How many days of statistics are kept.
const KEPT_DAYS: u64 = 90;

/// How often one bot came by.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Visits {
    /// How many requests it sent.
    pub requests: u64,
    /// How many of them were refused.
    pub refused: u64,
}

/// Which AI bots came by in a span of days, in UTC.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stats {
    /// The first day, as `YYYY-MM-DD`.
    pub from: String,
    /// The last day, as `YYYY-MM-DD`.
    pub to: String,
    /// The bots that came by, by name.
    pub bots: BTreeMap<String, Visits>,
}

impl Stats {
    /// How many requests AI bots sent.
    pub fn requests(&self) -> u64 {
        self.bots.values().map(|visits| visits.requests).sum()
    }

    /// How many of them were refused.
    pub fn refused(&self) -> u64 {
        self.bots.values().map(|visits| visits.refused).sum()
    }

    /// Whether no AI bot came by.
    pub fn is_quiet(&self) -> bool {
        self.bots.is_empty()
    }

    /// The bots with the most requests first.
    pub fn busiest(&self) -> Vec<(&str, Visits)> {
        let mut bots: Vec<(&str, Visits)> = self
            .bots
            .iter()
            .map(|(name, visits)| (name.as_str(), *visits))
            .collect();
        bots.sort_by(|a, b| b.1.requests.cmp(&a.1.requests).then(a.0.cmp(b.0)));
        bots
    }

    /// The span, as one day or as two.
    pub fn span(&self) -> String {
        match self.from == self.to {
            true => self.from.clone(),
            false => format!("{} to {}", self.from, self.to),
        }
    }

    fn add(&mut self, bots: &BTreeMap<String, Visits>) {
        for (name, visits) in bots {
            let known = self.bots.entry(name.clone()).or_default();
            known.requests += visits.requests;
            known.refused += visits.refused;
        }
    }
}

/// Counts in memory, and writes down what it counted.
#[derive(Clone)]
pub(crate) struct Counter {
    directory: PathBuf,
    counted: Arc<Mutex<BTreeMap<String, Visits>>>,
}

impl Counter {
    pub(crate) fn new(directory: PathBuf) -> Self {
        Self {
            directory,
            counted: Arc::default(),
        }
    }

    pub(crate) fn count(&self, bot: &str, refused: bool) {
        let mut counted = self.counted.lock().expect("the counts");
        // A request can claim any name, so the names that are remembered are capped.
        if counted.len() >= 500 && !counted.contains_key(bot) {
            return;
        }
        let visits = counted.entry(bot.to_owned()).or_default();
        visits.requests += 1;
        visits.refused += u64::from(refused);
    }

    /// Adds what was counted since the last time to this process's file of today, and removes
    /// the files of days long gone.
    pub(crate) fn write_down(&self) -> std::io::Result<()> {
        let counted = std::mem::take(&mut *self.counted.lock().expect("the counts"));
        if counted.is_empty() {
            return Ok(());
        }

        let today = day(0);
        let path = self
            .directory
            .join(format!("{today}.{}.json", std::process::id()));
        let mut stats = Stats {
            bots: read_file(&path).unwrap_or_default(),
            ..Stats::default()
        };
        stats.add(&counted);

        std::fs::create_dir_all(&self.directory)?;
        // Written beside and moved into place, so a reader never sees half a file.
        let beside = path.with_extension("tmp");
        std::fs::write(&beside, serde_json::to_vec(&stats.bots).unwrap_or_default())?;
        std::fs::rename(&beside, &path)?;

        let oldest = day(KEPT_DAYS);
        for entry in std::fs::read_dir(&self.directory)?.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.ends_with(".json") && name.as_str() < oldest.as_str() {
                let _ = std::fs::remove_file(entry.path());
            }
        }

        Ok(())
    }

    /// The statistics of `days` days, the last of them `days_ago` days ago.
    pub(crate) fn stats(&self, days: u64, days_ago: u64) -> Stats {
        if let Err(error) = self.write_down() {
            tracing::warn!(target: "ai_bots", "The statistics couldn't be written: {error}");
        }

        let days = days.clamp(1, KEPT_DAYS);
        let mut stats = Stats {
            from: day(days_ago + days - 1),
            to: day(days_ago),
            ..Stats::default()
        };
        let files: Vec<PathBuf> = std::fs::read_dir(&self.directory)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .collect();

        for back in days_ago..days_ago + days {
            let prefix = format!("{}.", day(back));
            for path in &files {
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                if name.starts_with(&prefix)
                    && name.ends_with(".json")
                    && let Some(bots) = read_file(path)
                {
                    stats.add(&bots);
                }
            }
        }

        stats
    }
}

fn read_file(path: &Path) -> Option<BTreeMap<String, Visits>> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

/// The day that was `days_ago` days ago, as `YYYY-MM-DD` in UTC. `0` is today.
fn day(days_ago: u64) -> String {
    let today = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs() / 86_400);

    date_of(today.saturating_sub(days_ago))
}

/// The date of a day counted from 1970-01-01, by Howard Hinnant's algorithm.
fn date_of(days: u64) -> String {
    let shifted = days as i64 + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_shifted = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_shifted + 2) / 5 + 1;
    let month = if month_shifted < 10 {
        month_shifted + 3
    } else {
        month_shifted - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);

    format!("{year:04}-{month:02}-{day:02}")
}

#[cfg(test)]
mod tests {
    use super::date_of;

    #[test]
    fn days_become_dates() {
        assert_eq!(date_of(0), "1970-01-01");
        assert_eq!(date_of(19_782), "2024-02-29");
        assert_eq!(date_of(20_789), "2026-12-02");
    }
}
