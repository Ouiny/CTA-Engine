//! Achievements kept on the host, with no service behind them.
//!
//! The title unlocks an achievement by a request to the achievements
//! service, and before sending it asks the user's token and signature for
//! that very request (`xuser`, "token and signature"), handing over the
//! method, the address and the body. The token is refused as ever and
//! nothing leaves the machine, but the body says which achievement and how
//! far: that is read here and kept beside the saves, in `achievements.txt`,
//! one line per achievement: its id, the percentage reached, and when (Unix
//! seconds).
//!
//! The title only tries any of this when told the console has internet
//! access, so the whole of it is asked for: `LARP_ACHIEVEMENTS=1`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use crate::runtime;

/// `LARP_ACHIEVEMENTS=1`: the title is told it has internet access (it
/// reaches nothing all the same) and what it unlocks is kept.
pub fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var("LARP_ACHIEVEMENTS").is_ok_and(|v| v == "1");
        if on {
            tracing::info!(
                "achievements: kept on this PC; the title is told it has internet access and reaches nothing"
            );
        }
        on
    })
}

/// One achievement: the percentage reached and when it got there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Reached {
    percent: u32,
    at: u64,
}

/// The file's lines, by achievement id.
type Kept = BTreeMap<String, Reached>;

/// What the file holds, read once, and where it is.
fn kept() -> &'static Mutex<(PathBuf, Kept)> {
    static KEPT: OnceLock<Mutex<(PathBuf, Kept)>> = OnceLock::new();
    KEPT.get_or_init(|| {
        let file = runtime::title().storage.with_file_name("achievements.txt");
        let kept = std::fs::read_to_string(&file)
            .map(|t| parse_file(&t))
            .unwrap_or_default();
        Mutex::new((file, kept))
    })
}

fn parse_file(text: &str) -> Kept {
    text.lines()
        .filter_map(|line| {
            let mut parts = line.split('\t');
            let id = parts.next()?.trim();
            let percent = parts.next()?.trim().parse().ok()?;
            let at = parts.next().and_then(|a| a.trim().parse().ok()).unwrap_or(0);
            (!id.is_empty() && !id.starts_with('#')).then(|| (id.to_owned(), Reached { percent, at }))
        })
        .collect()
}

fn file_text(kept: &Kept) -> String {
    let mut text = String::from("# id\tpercent\twhen (Unix seconds)\n");
    for (id, r) in kept {
        text.push_str(&format!("{id}\t{}\t{}\n", r.percent, r.at));
    }
    text
}

/// Written whole beside itself, then put in place, so a reader never sees
/// half a file.
fn write(file: &Path, kept: &Kept) -> std::io::Result<()> {
    let beside = file.with_extension("txt.new");
    std::fs::write(&beside, file_text(kept))?;
    std::fs::rename(&beside, file)
}

/// The value after `"key"` and its colon, from `from` on: the text between
/// quotes, or the bare word (a number) up to a comma or a closing bracket.
fn value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let at = text.find(&format!("\"{key}\""))? + key.len() + 2;
    let rest = text[at..].trim_start().strip_prefix(':')?.trim_start();
    match rest.strip_prefix('"') {
        Some(quoted) => quoted.find('"').map(|end| &quoted[..end]),
        None => {
            let end = rest.find([',', '}', ']']).unwrap_or(rest.len());
            Some(rest[..end].trim())
        }
    }
}

/// The achievements a progress update names and how far each is, from the
/// request's body: `"achievements":[{"id":"7","percentComplete":100}, …]`.
fn updates(body: &str) -> Vec<(String, u32)> {
    let Some(list) = body
        .find("\"achievements\"")
        .and_then(|at| body[at..].find('[').map(|open| &body[at + open + 1..]))
    else {
        return Vec::new();
    };
    let list = &list[..list.find(']').unwrap_or(list.len())];
    list.split('}')
        .filter_map(|one| {
            let id = value(one, "id")?;
            let percent = value(one, "percentComplete")?.parse::<f64>().ok()?;
            let sound = !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
            sound.then(|| (id.to_owned(), percent.clamp(0.0, 100.0) as u32))
        })
        .collect()
}

/// Whether the request is a progress update to the achievements service.
fn is_update(method: &str, url: &str) -> bool {
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://")).unwrap_or(url);
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    method.eq_ignore_ascii_case("POST")
        && host.eq_ignore_ascii_case("achievements.xboxlive.com")
        && path.split('?').next().is_some_and(|p| p.trim_end_matches('/').ends_with("/update"))
}

/// Keeps what `news` brings that goes further than what is held; the ids
/// that changed, with whether each is now unlocked.
fn keep(kept: &mut Kept, news: &[(String, u32)], now: u64) -> Vec<(String, u32)> {
    let mut changed = Vec::new();
    for (id, percent) in news {
        let further = kept.get(id).is_none_or(|r| r.percent < *percent);
        if further {
            kept.insert(id.clone(), Reached { percent: *percent, at: now });
            changed.push((id.clone(), *percent));
        }
    }
    changed
}

/// A request the title asked a token for: when it is a progress update of
/// achievements, what it says is kept. Called with the request's method,
/// address and body.
pub fn asked(method: &str, url: &str, body: &[u8]) {
    if !on() || !is_update(method, url) {
        return;
    }
    let body = String::from_utf8_lossy(body);
    let news = updates(&body);
    if news.is_empty() {
        tracing::warn!(%body, "achievements: a progress update that names none, nothing kept");
        return;
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let mut held = kept().lock().unwrap_or_else(|e| e.into_inner());
    let (file, kept) = &mut *held;
    let changed = keep(kept, &news, now);
    if changed.is_empty() {
        return;
    }
    for (id, percent) in &changed {
        if *percent >= 100 {
            tracing::info!(id, "achievements: unlocked");
        } else {
            tracing::info!(id, percent, "achievements: progress");
        }
    }
    if let Err(error) = write(file, kept) {
        tracing::warn!(%error, file = %file.display(), "achievements: not written");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BODY: &str = r#"{"action":"progressUpdate","serviceConfigId":"00000000-0000-0000-0000-00007952987a","titleId":2035456122,"userId":"2533274790395905","achievements":[{"id":"7","percentComplete":100}]}"#;

    #[test]
    fn a_progress_update_names_its_achievements() {
        assert_eq!(updates(BODY), [("7".to_owned(), 100)]);
        // Spaces, a bare id, several at once, a fraction.
        let more = r#"{ "achievements" : [ { "id" : 12 , "percentComplete" : 50.5 }, {"percentComplete":100,"id":"3"} ], "userId":"1" }"#;
        assert_eq!(updates(more), [("12".to_owned(), 50), ("3".to_owned(), 100)]);
        // Nothing to read: none, never a guess.
        for none in ["", "{}", r#"{"achievements":[]}"#, r#"{"achievements":[{"id":"7"}]}"#, r#"{"achievements":[{"id":"a b","percentComplete":100}]}"#, r#"{"id":"7","percentComplete":100}"#] {
            assert!(updates(none).is_empty(), "{none}");
        }
    }

    #[test]
    fn only_a_post_to_the_achievements_update_counts() {
        let url = "https://achievements.xboxlive.com/users/xuid(1)/achievements/00000000-0000-0000-0000-00007952987a/update";
        assert!(is_update("POST", url) && is_update("post", &format!("{url}?a=1")));
        assert!(!is_update("GET", url));
        assert!(!is_update("POST", "https://achievements.xboxlive.com/users/xuid(1)/achievements?titleId=1"));
        assert!(!is_update("POST", "https://userpresence.xboxlive.com/users/xuid(1)/update"));
        assert!(!is_update("POST", "https://example.com/achievements.xboxlive.com/update"));
    }

    #[test]
    fn what_goes_further_is_kept_and_the_file_reads_back() {
        let mut kept = Kept::new();
        assert_eq!(keep(&mut kept, &[("7".into(), 40)], 10), [("7".to_owned(), 40)]);
        // The same again, or less: nothing changes, the first time stays.
        assert!(keep(&mut kept, &[("7".into(), 40), ("7".into(), 10)], 20).is_empty());
        assert_eq!(keep(&mut kept, &[("7".into(), 100), ("3".into(), 100)], 30).len(), 2);
        assert!(keep(&mut kept, &[("7".into(), 100)], 40).is_empty());
        assert_eq!(kept["7"], Reached { percent: 100, at: 30 });
        assert_eq!(parse_file(&file_text(&kept)), kept);
        // A file touched by hand: what cannot be read is left out.
        assert_eq!(parse_file("# x\n\n7\t100\n9\tmany\t3\n 4 \t 50 \t 8 \n").len(), 2);
    }

    #[test]
    fn the_file_is_put_in_place_whole() {
        let dir = std::env::temp_dir().join(format!("larp-achievements-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("achievements.txt");
        let kept: Kept = [("7".to_owned(), Reached { percent: 100, at: 5 })].into();
        write(&file, &kept).unwrap();
        write(&file, &kept).unwrap();
        assert_eq!(parse_file(&std::fs::read_to_string(&file).unwrap()), kept);
        assert!(!file.with_extension("txt.new").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
