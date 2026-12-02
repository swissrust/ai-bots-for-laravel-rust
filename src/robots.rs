use crate::bots::{BOTS, Purpose};

/// The rules for `robots.txt` that ask the bots of the given purposes to stay away from the
/// whole site.
///
/// The names that exist only for `robots.txt`, `Google-Extended` and `Applebot-Extended`, are
/// among the training bots. They are the only way to tell Google and Apple not to train on a
/// site, because their pages are fetched by the crawlers of their search engines.
///
/// ```
/// let rules = ai_bots::robots_txt(&[ai_bots::Purpose::Training]);
///
/// assert!(rules.contains("User-agent: GPTBot\n"));
/// assert!(rules.contains("User-agent: Google-Extended\n"));
/// assert!(rules.ends_with("Disallow: /\n"));
/// assert!(!rules.contains("ChatGPT-User"));
/// ```
pub fn robots_txt(purposes: &[Purpose]) -> String {
    let names: String = BOTS
        .iter()
        .filter(|bot| purposes.contains(&bot.purpose))
        .map(|bot| format!("User-agent: {}\n", bot.name))
        .collect();

    if names.is_empty() {
        String::new()
    } else {
        format!("{names}Disallow: /\n")
    }
}
