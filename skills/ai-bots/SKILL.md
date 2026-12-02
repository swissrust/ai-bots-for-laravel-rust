---
name: ai-bots
description: Recognizes, counts, and optionally refuses AI crawlers (training bots, AI search engines, AI assistants) in a Laravel for Rust application, with the ai-bots-for-laravel-rust package. Use when blocking AI training bots, writing robots.txt rules for them, checking which AI bots visit, or mailing a summary of them.
---

# AI bots

The package is a global middleware that recognizes AI bots by their user agent, logs them (target `ai_bots`), counts them, and refuses those whose purpose is blocked.

## Settings

- `AI_BOTS_BLOCK`: the purposes to refuse, separated by commas: `training`, `search`, `assistant`. Empty refuses none. Blocking `training` is the usual choice; blocking `search` and `assistant` removes the site from AI answers.
- `AI_BOTS_ALLOW`: bot names never refused, such as `GPTBot`.
- `AI_BOTS_ALSO_BLOCK`: parts of user agents to refuse in addition.
- `AI_BOTS_NOAI_HEADER=true` adds `X-Robots-Tag: noai, noimageai` to every response.

A user agent is a claim: a bot that lies about its name isn't recognized. Blocking keeps the honest ones out.

## Commands

```sh
laravel ai-bots:list                         # every known bot and what happens to it
laravel ai-bots:robots --purposes training   # rules for robots.txt
laravel ai-bots:report --days 7              # who came by
laravel ai-bots:report --days 7 --yesterday --mail --unless-quiet
```

## In code

```rust
if let Some(bot) = ai_bots::detect(request.header("user-agent").unwrap_or_default()) {
    // bot.name, bot.operator, bot.purpose
}

let rules = ai_bots::robots_txt(&[ai_bots::Purpose::Training]);
let week = ai_bots::stats(7).await?;   // week.busiest(), week.requests(), week.refused()
```

Serve `robots_txt` from a `/robots.txt` route, together with your own rules. Some bots exist only as `robots.txt` names: they can be asked, not refused.

## Scheduled, by email

```rust
schedule.command("ai-bots:report --days 7 --yesterday --mail").weekly().mondays().at("07:00");
```

with `AI_BOTS_MAIL_TO=web@example.com`.

## Agents

With `mcp-for-laravel-rust` registered, agents get `ai_bots_stats` and `ai_bots_detect`.
