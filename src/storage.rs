use crate::types::{Record, MAX_RECORDS};
use std::{fs, path::PathBuf};

fn highscore_path() -> PathBuf {
    let data_root = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
    data_root.join("rcii-pacman/highscore.txt")
}
pub(crate) fn read_highscore() -> u32 {
    fs::read_to_string(highscore_path())
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0)
}
fn records_path() -> PathBuf {
    highscore_path().with_file_name("records.txt")
}
pub(crate) fn read_records() -> Vec<Record> {
    let mut records: Vec<Record> = fs::read_to_string(records_path())
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            Some(Record {
                score: fields.next()?.parse().ok()?,
                level: fields.next()?.parse().ok()?,
            })
        })
        .collect();
    records.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| b.level.cmp(&a.level)));
    records.truncate(MAX_RECORDS);
    records
}
pub(crate) fn save_record(record: Record) -> Vec<Record> {
    let mut records = read_records();
    records.push(record);
    records.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| b.level.cmp(&a.level)));
    records.truncate(MAX_RECORDS);
    let path = records_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let contents = records
        .iter()
        .map(|r| format!("{} {}", r.score, r.level))
        .collect::<Vec<_>>()
        .join("\n");
    let _ = fs::write(path, contents);
    records
}
pub(crate) fn save_highscore(value: u32) {
    let path = highscore_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, value.to_string());
}
