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

/// Show which AI bots came by, or send it by email.
#[command("ai-bots:report")]
pub async fn report(
    /// How many days to sum.
    #[arg(long, default_value_t = 1)]
    days: u64,
    /// End with yesterday instead of today. Days are counted in UTC.
    #[arg(long)]
    yesterday: bool,
    /// Print the statistics as JSON.
    #[arg(long)]
    json: bool,
    /// Also send the summary by email, to the addresses in AI_BOTS_MAIL_TO.
    #[arg(long)]
    mail: bool,
    /// Send the summary to these addresses instead, separated by commas.
    #[arg(long)]
    mail_to: Option<String>,
    /// With --mail or --mail-to, send nothing when no AI bot came by.
    #[arg(long)]
    unless_quiet: bool,
    config: Section<AiBotsConfig>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let stats = laravel::container::resolve::<crate::stats::Counter>()
        .await?
        .stats(days, u64::from(yesterday));

    if json {
        console.line(serde_json::to_string_pretty(&stats).unwrap_or_default());
    } else if stats.is_quiet() {
        console.line(format!("No AI bot came by, {} (UTC).", stats.span()));
    } else {
        console.line(format!("AI bots, {} (UTC)", stats.span()));
        console.new_line();
        let rows: Vec<[String; 3]> = stats
            .busiest()
            .into_iter()
            .map(|(name, visits)| {
                [
                    name.to_owned(),
                    visits.requests.to_string(),
                    visits.refused.to_string(),
                ]
            })
            .collect();
        console.table(["Bot", "Requests", "Refused"], rows);
    }

    if (mail || mail_to.is_some()) && !(unless_quiet && stats.is_quiet()) {
        let addresses = mail_to
            .or_else(|| config.mail_to.clone())
            .unwrap_or_default();
        let recipients: Vec<crate::Recipient> = addresses
            .split(',')
            .map(str::trim)
            .filter(|address| !address.is_empty())
            .map(crate::Recipient::new)
            .collect();
        if recipients.is_empty() {
            console.error(
                "There is nobody to send the summary to. Set AI_BOTS_MAIL_TO, or pass --mail-to.",
            );
            return Ok(1);
        }

        laravel::notification::to(&recipients)
            .send(crate::SummaryNotification::new(stats))
            .await?;
        console.success(format!(
            "The summary was sent to {} address(es).",
            recipients.len()
        ));
    }

    Ok(0)
}
