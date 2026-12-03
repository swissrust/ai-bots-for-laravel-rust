---
name: ai-bots
description: Recognizes, counts, and optionally refuses the crawlers of AI companies in a Laravel for Rust application with the ai-bots-for-laravel-rust package, which sorts bots such as GPTBot, ClaudeBot, PerplexityBot, and ChatGPT-User by purpose (training, search, assistant). Use when asked to block AI crawlers or AI scrapers, to stop a site from being used for training, to keep a site out of or in ChatGPT, Claude, or Perplexity answers, to write robots.txt rules for AI bots, to find out which AI bots visit and how often, to treat requests from AI bots differently in a handler, or to mail a summary of AI traffic.
---

# AI bots

The `ai_bots` crate is a global middleware, first in line. It recognizes AI bots by their user agent, logs each request (target `ai_bots`, message `AI bot`, with `bot=`, `operator=`, `purpose=`, `refused=`, and `path=`), counts it, and answers `403 Forbidden` when the bot's purpose is blocked. Out of the box it refuses none.

| Purpose | The bot | Examples |
| --- | --- | --- |
| `training` | Collects pages to train models on | GPTBot, ClaudeBot, CCBot, Bytespider, Meta-ExternalAgent |
| `search` | Indexes pages for an AI search engine, which links back | OAI-SearchBot, PerplexityBot, Claude-SearchBot |
| `assistant` | Fetches one page because a person asked about it | ChatGPT-User, Claude-User, Perplexity-User |

Reach for it when the question is about AI crawlers. Not the right tool for:

- scanners, attacks, and blocking by address: `firewall-for-laravel-rust`;
- ordinary search engines (Googlebot, bingbot): they are not AI bots here, and `detect` returns `None` for them;
- bots that pretend to be browsers: a user agent is whatever the sender writes, and those aren't recognized;
- granting anything to a bot: anyone may claim to be GPTBot. Refuse on the name, never grant on it.

## Setting it up

```rust
Application::configure().with_providers(|providers| {
    providers.add(ai_bots::AiBotsServiceProvider);
});
```

| Variable | Default | |
| --- | --- | --- |
| `AI_BOTS_BLOCK` | | Purposes to refuse, separated by commas: `training`, `search`, `assistant`, or `all`. Empty refuses none |
| `AI_BOTS_ALLOW` | | Bot names never refused, such as `ClaudeBot` |
| `AI_BOTS_ALSO_BLOCK` | | Parts of user agents to refuse, for bots the package doesn't know: `NewCrawler`. Not consulted for a user agent the package recognizes |
| `AI_BOTS_NOAI_HEADER` | `false` | Adds `X-Robots-Tag: noai, noimageai` to every response |
| `AI_BOTS_MAIL_TO` | | Who gets `ai-bots:report --mail` |
| `AI_BOTS_ENABLED`, `AI_BOTS_STORAGE` | `true`, `ai-bots` | Off, no request is logged, counted, or refused. The directory under `storage` |

What the user asks for, and what to set:

| Request | Setting |
| --- | --- |
| "Don't let them train on us" | `AI_BOTS_BLOCK=training`, and the `robots.txt` rules below |
| "Keep us out of AI altogether" | `AI_BOTS_BLOCK=all`, and `ai-bots:robots --purposes all`. Say that the site then disappears from AI search and from assistants' answers |
| "Who is crawling us?" | Nothing: read `ai-bots:report --days 7` or `ai_bots_stats` |

## robots.txt

Refusing isn't enough. Google and Apple train on what their search crawlers fetch, so they can only be asked, by the names `Google-Extended` and `Applebot-Extended` in `robots.txt`. `ai-bots:list` shows these as `robots.txt only`. Do both: block, and publish the rules.

```sh
laravel ai-bots:robots                              # training bots; paste into public/robots.txt
laravel ai-bots:robots --purposes training,search   # or all
```

Or serve them from a route, together with the application's own rules:

```rust
use ai_bots::Purpose;

async fn robots() -> String {
    format!(
        "User-agent: *\nDisallow: /admin\n\n{}",
        ai_bots::robots_txt(&[Purpose::Training])
    )
}
```

## Commands

```sh
laravel ai-bots:list                         # every known bot: refused, logged, or robots.txt only
laravel ai-bots:report --days 7              # who came by, how often, how many refused; also --json
laravel ai-bots:report --days 7 --yesterday --mail --unless-quiet
```

`--mail-to <ADDRESSES>` sends elsewhere than `AI_BOTS_MAIL_TO`. Without an address, the command exits with `1`.

## In code

```rust
if let Some(bot) = ai_bots::detect(request.header("user-agent").unwrap_or_default()) {
    bot.name;     // "GPTBot"
    bot.operator; // "OpenAI"
    bot.purpose;  // ai_bots::Purpose::Training
}

let week = ai_bots::stats(7).await?;   // the last 7 days, today included, in UTC; 90 are kept
week.requests();                       // from all bots
week.refused();
week.busiest();                        // Vec<(&str, Visits)>, with visits.requests and visits.refused
```

`detect` takes the user agent as `&str` and returns `Option<&'static Bot>`. `ai_bots::BOTS` is the whole list. `stats` fails when the provider isn't registered. Whatever a handler does for a bot must be harmless when the name is forged: a lighter page, a counter, another cache policy. Never content an ordinary visitor wouldn't get.

Scheduled, by email:

```rust
schedule.command("ai-bots:report --days 7 --yesterday --mail").weekly().mondays().at("07:00");
```

## MCP tools

| Tool | Arguments | |
| --- | --- | --- |
| `ai_bots_stats` | `days` (a whole number, 7 by default, 90 at most) | `from`, `to`, `requests`, `refused`, and `bots`, the busiest first, each with `bot`, `requests`, and `refused` |
| `ai_bots_detect` | `user_agent` | `ai_bot`, and for a known bot `name`, `operator`, `purpose` |

Both need the ability `ai-bots.read`. In the tool's answer `bots` is a list; in `ai-bots:report --json` it is an object by name, without the totals. `ai_bots_detect` answers `ai_bot: false` for a user agent that only matches `AI_BOTS_ALSO_BLOCK`, though such a request is refused and counted under the part in lower case.

To answer "which AI bots visit us": `ai_bots_stats`. To decide what to block: read the purposes of the busiest bots, propose `AI_BOTS_BLOCK`, and let the user set it. To explain a line in an access log: `ai_bots_detect` with its user agent.

## Testing

```rust
const GPTBOT: &str = "Mozilla/5.0 AppleWebKit/537.36 (KHTML, like Gecko; compatible; GPTBot/1.2; +https://openai.com/gptbot)";

app.get("/").header("user-agent", GPTBOT).await.assert_forbidden();   // with AI_BOTS_BLOCK=training
app.get("/").await.assert_ok();
```

Set the variables with `.with_envs([("AI_BOTS_BLOCK", "training")])` on the test application.

## Mistakes to avoid

- Setting `AI_BOTS_BLOCK=all` when the user said "training". It takes the site out of AI search and assistants.
- Listing a purpose in `AI_BOTS_ALLOW`, or a bot's name in `AI_BOTS_BLOCK`. `BLOCK` takes purposes; `ALLOW` takes names.
- Using `AI_BOTS_ALSO_BLOCK` for a bot the package knows. It is only consulted for user agents the package doesn't recognize, so `AI_BOTS_ALSO_BLOCK=ChatGPT-User` refuses nothing. To refuse one known bot, block its purpose and put the others of that purpose in `AI_BOTS_ALLOW`.
- Blocking Googlebot or Applebot to stop training. That removes the site from search. Use the `robots.txt` names.
- Writing a middleware that matches user agents. The package's list is the one to extend, with `AI_BOTS_ALSO_BLOCK`.
- Granting on a bot's name what an ordinary visitor wouldn't get. The name is a claim, and anyone can send it.

Limits: see the README section "What it can't do".
