use laravel::config::Section;

use crate::bots::Purpose;

/// The package's configuration, read from the `AI_BOTS_*` environment variables.
#[derive(Debug, Clone, Section)]
pub struct AiBotsConfig {
    /// Whether requests are looked at.
    #[env("AI_BOTS_ENABLED", default = true)]
    pub enabled: bool,
    /// Which bots are refused, by their purpose, separated by commas: `training`, `search`,
    /// `assistant`, or `all`. Empty refuses none.
    #[env("AI_BOTS_BLOCK")]
    pub block: Option<String>,
    /// The names of bots that are never refused, separated by commas, such as `ClaudeBot`.
    #[env("AI_BOTS_ALLOW")]
    pub allow: Option<String>,
    /// More user agents to refuse, as parts of their names, separated by commas. For bots the
    /// package doesn't know yet.
    #[env("AI_BOTS_ALSO_BLOCK")]
    pub also_block: Option<String>,
    /// Whether every response says `X-Robots-Tag: noai, noimageai`. No standard defines the
    /// header, and only some crawlers read it.
    #[env("AI_BOTS_NOAI_HEADER", default = false)]
    pub noai_header: bool,
    /// Where the statistics are kept, relative to the storage directory.
    #[env("AI_BOTS_STORAGE", default = "ai-bots".to_owned())]
    pub storage: String,
    /// Who receives the summary by email when `ai-bots:report` runs with `--mail`: one or more
    /// addresses, separated by commas.
    #[env("AI_BOTS_MAIL_TO")]
    pub mail_to: Option<String>,
}

impl AiBotsConfig {
    /// Whether bots of a purpose are refused.
    pub fn blocks(&self, purpose: Purpose) -> bool {
        self.block
            .as_deref()
            .unwrap_or_default()
            .split(',')
            .any(|blocked| {
                blocked.trim().eq_ignore_ascii_case("all")
                    || Purpose::parse(blocked) == Some(purpose)
            })
    }

    /// Whether a bot is never refused, by its name.
    pub fn allows(&self, name: &str) -> bool {
        self.allow
            .as_deref()
            .unwrap_or_default()
            .split(',')
            .any(|allowed| allowed.trim().eq_ignore_ascii_case(name))
    }

    pub(crate) fn also_blocked(&self) -> Vec<String> {
        self.also_block
            .as_deref()
            .unwrap_or_default()
            .split(',')
            .map(|part| part.trim().to_ascii_lowercase())
            .filter(|part| !part.is_empty())
            .collect()
    }
}
