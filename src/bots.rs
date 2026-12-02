use std::fmt;

/// Why an AI company's bot reads a page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Purpose {
    /// It collects pages to train models on.
    Training,
    /// It indexes pages for an AI search engine, which shows them with a link.
    Search,
    /// It fetches a page because a person asked an assistant about it.
    Assistant,
}

impl Purpose {
    /// The purpose's name, such as `training`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Training => "training",
            Self::Search => "search",
            Self::Assistant => "assistant",
        }
    }

    pub(crate) fn parse(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "training" => Some(Self::Training),
            "search" => Some(Self::Search),
            "assistant" => Some(Self::Assistant),
            _ => None,
        }
    }
}

impl fmt::Display for Purpose {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// A bot of an AI company.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bot {
    /// The bot's name, which is also what it answers to in `robots.txt`.
    pub name: &'static str,
    /// The company that runs it.
    pub operator: &'static str,
    /// Why it reads pages.
    pub purpose: Purpose,
    /// Whether the bot sends its name as its user agent. Some names exist only for `robots.txt`:
    /// the pages are fetched by the company's ordinary crawler, which reads the rule.
    pub sends_user_agent: bool,
}

const fn bot(name: &'static str, operator: &'static str, purpose: Purpose) -> Bot {
    Bot {
        name,
        operator,
        purpose,
        sends_user_agent: true,
    }
}

const fn robots_only(name: &'static str, operator: &'static str) -> Bot {
    Bot {
        name,
        operator,
        purpose: Purpose::Training,
        sends_user_agent: false,
    }
}

/// The AI bots the package knows, as their operators document them.
///
/// A name that is the beginning of another comes after it, so that `Meta-ExternalFetcher` isn't
/// taken for `Meta-ExternalAgent`'s sibling by accident.
pub const BOTS: &[Bot] = &[
    // OpenAI
    bot("GPTBot", "OpenAI", Purpose::Training),
    bot("OAI-SearchBot", "OpenAI", Purpose::Search),
    bot("ChatGPT-User", "OpenAI", Purpose::Assistant),
    // Anthropic
    bot("ClaudeBot", "Anthropic", Purpose::Training),
    bot("Claude-SearchBot", "Anthropic", Purpose::Search),
    bot("Claude-User", "Anthropic", Purpose::Assistant),
    bot("anthropic-ai", "Anthropic", Purpose::Training),
    bot("Claude-Web", "Anthropic", Purpose::Training),
    // Google and Apple train with what their search crawlers fetch, and offer a name to opt out.
    robots_only("Google-Extended", "Google"),
    robots_only("Applebot-Extended", "Apple"),
    // Meta
    bot("Meta-ExternalAgent", "Meta", Purpose::Training),
    bot("Meta-ExternalFetcher", "Meta", Purpose::Assistant),
    bot("FacebookBot", "Meta", Purpose::Training),
    // Perplexity
    bot("PerplexityBot", "Perplexity", Purpose::Search),
    bot("Perplexity-User", "Perplexity", Purpose::Assistant),
    // Others that train models, or collect data for those who do
    bot("CCBot", "Common Crawl", Purpose::Training),
    bot("Bytespider", "ByteDance", Purpose::Training),
    bot("Amazonbot", "Amazon", Purpose::Training),
    bot("cohere-training-data-crawler", "Cohere", Purpose::Training),
    bot("cohere-ai", "Cohere", Purpose::Assistant),
    bot("Diffbot", "Diffbot", Purpose::Training),
    bot("AI2Bot", "Allen Institute for AI", Purpose::Training),
    bot("Omgilibot", "Webz.io", Purpose::Training),
    bot("Omgili", "Webz.io", Purpose::Training),
    bot("ImagesiftBot", "Hive", Purpose::Training),
    bot("Timpibot", "Timpi", Purpose::Training),
    bot("PanguBot", "Huawei", Purpose::Training),
    bot("img2dataset", "img2dataset", Purpose::Training),
    // Others that search or answer
    bot("YouBot", "You.com", Purpose::Search),
    bot("DuckAssistBot", "DuckDuckGo", Purpose::Assistant),
    bot("MistralAI-User", "Mistral", Purpose::Assistant),
];

/// The AI bot a user agent belongs to, or `None` for a browser, a search engine, or a bot the
/// package doesn't know.
///
/// A user agent is whatever the sender writes. A bot that hides behind a browser's isn't found,
/// and anyone may claim to be a bot.
pub fn detect(user_agent: &str) -> Option<&'static Bot> {
    let user_agent = user_agent.to_ascii_lowercase();

    BOTS.iter()
        .filter(|bot| bot.sends_user_agent)
        .find(|bot| user_agent.contains(&bot.name.to_ascii_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bots_are_recognized_by_the_user_agents_they_document() {
        for (user_agent, name, purpose) in [
            (
                "Mozilla/5.0 AppleWebKit/537.36 (KHTML, like Gecko; compatible; GPTBot/1.2; +https://openai.com/gptbot)",
                "GPTBot",
                Purpose::Training,
            ),
            (
                "Mozilla/5.0 AppleWebKit/537.36 (KHTML, like Gecko); compatible; ChatGPT-User/1.0; +https://openai.com/bot",
                "ChatGPT-User",
                Purpose::Assistant,
            ),
            (
                "Mozilla/5.0 (compatible; ClaudeBot/1.0; +claudebot@anthropic.com)",
                "ClaudeBot",
                Purpose::Training,
            ),
            (
                "Mozilla/5.0 (compatible; PerplexityBot/1.0; +https://perplexity.ai/perplexitybot)",
                "PerplexityBot",
                Purpose::Search,
            ),
            (
                "CCBot/2.0 (https://commoncrawl.org/faq/)",
                "CCBot",
                Purpose::Training,
            ),
            (
                "meta-externalfetcher/1.1 (+https://developers.facebook.com/docs/sharing/webmasters/crawler)",
                "Meta-ExternalFetcher",
                Purpose::Assistant,
            ),
            (
                "Mozilla/5.0 (Linux; Android 5.0) AppleWebKit/537.36 (compatible; Bytespider; spider-feedback@bytedance.com)",
                "Bytespider",
                Purpose::Training,
            ),
        ] {
            let bot = detect(user_agent).unwrap_or_else(|| panic!("{user_agent} is a bot"));

            assert_eq!((bot.name, bot.purpose), (name, purpose));
        }
    }

    #[test]
    fn browsers_and_search_engines_are_not_ai_bots() {
        for user_agent in [
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15",
            "Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)",
            "Mozilla/5.0 (compatible; bingbot/2.0; +http://www.bing.com/bingbot.htm)",
            "Mozilla/5.0 (Applebot/0.1; +http://www.apple.com/go/applebot)",
            "curl/8.7.1",
            "",
        ] {
            assert_eq!(detect(user_agent), None, "{user_agent}");
        }
    }

    #[test]
    fn no_name_hides_a_later_one() {
        for (index, later) in BOTS.iter().enumerate() {
            for earlier in &BOTS[..index] {
                assert!(
                    !later
                        .name
                        .to_ascii_lowercase()
                        .contains(&earlier.name.to_ascii_lowercase()),
                    "{} would be taken for {}",
                    later.name,
                    earlier.name
                );
            }
        }
    }
}
