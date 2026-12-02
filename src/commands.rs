use laravel::config::Section;
use laravel::console::{Console, command};

use crate::bots::{BOTS, Purpose};
use crate::config::AiBotsConfig;
use crate::robots::robots_txt;

/// List the AI bots the package knows, and what happens to each.
#[command("ai-bots:list")]
pub async fn list(config: Section<AiBotsConfig>, console: &mut Console) {
    let rows = BOTS.iter().map(|bot| {
        let fate = if !bot.sends_user_agent {
            "robots.txt only"
        } else if config.enabled && config.blocks(bot.purpose) && !config.allows(bot.name) {
            "refused"
        } else {
            "logged"
        };

        [bot.name, bot.operator, bot.purpose.as_str(), fate]
    });

    console.table(["Bot", "Operator", "Purpose", "Requests are"], rows);
}

/// Print the robots.txt rules that ask AI bots to stay away.
#[command("ai-bots:robots")]
pub async fn robots(
    /// Which bots to ask, by their purpose, separated by commas: training, search, assistant, or all.
    #[arg(long, default_value = "training")]
    purposes: String,
    console: &mut Console,
) -> u8 {
    let mut chosen = Vec::new();

    for name in purposes.split(',') {
        match (
            name.trim().eq_ignore_ascii_case("all"),
            Purpose::parse(name),
        ) {
            (true, _) => chosen.extend([Purpose::Training, Purpose::Search, Purpose::Assistant]),
            (false, Some(purpose)) => chosen.push(purpose),
            (false, None) => {
                console.error(format!(
                    "`{}` isn't training, search, assistant, or all.",
                    name.trim()
                ));
                return 1;
            }
        }
    }

    console.line(robots_txt(&chosen).trim_end());

    0
}
