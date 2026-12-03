# AI Bots for Laravel Rust

[![crates.io](https://img.shields.io/crates/v/ai-bots-for-laravel-rust.svg)](https://crates.io/crates/ai-bots-for-laravel-rust)
[![docs.rs](https://img.shields.io/docsrs/ai-bots-for-laravel-rust)](https://docs.rs/ai-bots-for-laravel-rust)
[![tests](https://github.com/swissrust/ai-bots-for-laravel-rust/actions/workflows/tests.yml/badge.svg)](https://github.com/swissrust/ai-bots-for-laravel-rust/actions/workflows/tests.yml)
[![license](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE.md)

Recognizes the crawlers of AI companies in your [Laravel for Rust](https://github.com/laravel/rust-framework) application, and lets you decide what they may do.

AI companies read the web with three kinds of bots, and you may feel differently about each:

| Purpose | What the bot does | Examples |
| --- | --- | --- |
| `training` | Collects pages to train models on. You get nothing back. | GPTBot, ClaudeBot, CCBot, Bytespider, Meta-ExternalAgent |
| `search` | Indexes pages for an AI search engine, which links to you. | OAI-SearchBot, PerplexityBot, Claude-SearchBot |
| `assistant` | Fetches one page because a person asked about it just now. | ChatGPT-User, Claude-User, Perplexity-User |

Most sites that mind being trained on still want to be found and quoted. So the package tells the three apart:

```ini
AI_BOTS_BLOCK=training
```

```text
INFO ai_bots: AI bot bot="GPTBot" operator="OpenAI" purpose="training" refused=true path="/blog/sourdough"
INFO ai_bots: AI bot bot="ChatGPT-User" operator="OpenAI" purpose="assistant" refused=false path="/blog/sourdough"
```

## Installation

```shell
cargo add ai-bots-for-laravel-rust
```

Register the provider in `src/app.rs`:

```rust
Application::configure().with_providers(|providers| {
    providers.add(ai_bots::AiBotsServiceProvider);
});
```

Out of the box, the package logs every AI bot it sees and refuses none. Read the log for a few days to learn who visits, then decide.

## Configuration

| Variable | Default | What it does |
| --- | --- | --- |
| `AI_BOTS_ENABLED` | `true` | Whether requests are looked at. |
| `AI_BOTS_BLOCK` | | Which bots get `403 Forbidden`, by purpose, separated by commas: `training`, `search`, `assistant`, or `all`. |
| `AI_BOTS_ALLOW` | | Bots that are never refused, by name, such as `ClaudeBot`. |
| `AI_BOTS_ALSO_BLOCK` | | More user agents to refuse, as parts of their names. For bots the package doesn't know yet. |
| `AI_BOTS_NOAI_HEADER` | `false` | Adds `X-Robots-Tag: noai, noimageai` to every response. No standard defines the header, and only some crawlers read it. |

```shell
laravel ai-bots:list
```

shows every bot the package knows, and what your configuration does with it.

## robots.txt

Refusing requests and asking in `robots.txt` do different jobs, and you want both:

- **`robots.txt` is the only way to reach Google and Apple.** They train on what their search crawlers fetch, and blocking those would take you out of search. Instead, they read the names `Google-Extended` and `Applebot-Extended` in `robots.txt`.
- **Refusing is the only thing that works on a bot that doesn't ask.** `robots.txt` is a request, and not every crawler honors it.

Print the rules, and paste them into `public/robots.txt`:

```shell
laravel ai-bots:robots
```

```text
User-agent: GPTBot
User-agent: ClaudeBot
User-agent: Google-Extended
User-agent: Applebot-Extended
…
Disallow: /
```

`--purposes training,search` or `--purposes all` asks more of them. To serve the rules from a route instead, `ai_bots::robots_txt(&[Purpose::Training])` returns them as text.

## In your own code

```rust
use ai_bots::Purpose;

if let Some(bot) = ai_bots::detect(request.header("user-agent").unwrap_or_default()) {
    bot.name;     // "GPTBot"
    bot.operator; // "OpenAI"
    bot.purpose;  // Purpose::Training
}
```

Use it to count AI traffic, to serve a shorter page, or to show assistants a version without the paywall's teaser. `ai_bots::BOTS` is the whole list.

## What it can't do

- **A user agent is whatever the sender writes.** A crawler that calls itself Safari isn't recognized, and the companies that ignore `robots.txt` are the ones that do this. The package handles the bots that say who they are, which are the large ones. For the rest, see [Firewall for Laravel Rust](https://github.com/swissrust/firewall-for-laravel-rust).
- **Anyone may claim to be a bot.** The package doesn't check that a request named GPTBot comes from OpenAI's addresses. For blocking, that doesn't matter. Don't *grant* anything on the name alone.
- **The list ages.** New bots appear every few months. The list holds the ones their operators documented when this version was released; add newer ones with `AI_BOTS_ALSO_BLOCK`, and update the package.
- **A refused request still reaches your application.** It costs no session, no database, and no rendering, but against a crawler that hammers a site, block at the network in front of it too.

## Statistics

Every recognized bot is counted by day, with how many of its requests were refused:

```sh
laravel ai-bots:report --days 7
```

```rust
let week = ai_bots::stats(7).await?;

week.requests();  // from all bots
week.refused();
week.busiest();   // [("GPTBot", Visits { requests: 412, refused: 412 }), ...]
```

Days are counted in UTC, and kept for 90 days in `storage/ai-bots`. Each process writes its own file every 15 seconds, so the numbers cover every server and worker on the machine.

### By email

With `--mail`, the report is sent to the addresses in `AI_BOTS_MAIL_TO`, through the framework's [notifications](https://laravel.com/rust/docs/notifications) and your application's mailer:

```ini
AI_BOTS_MAIL_TO=web@example.com
```

```rust
schedule.command("ai-bots:report --days 7 --yesterday --mail").weekly().mondays().at("07:00");
```

`--unless-quiet` sends nothing when no bot came by, and `--mail-to` sends to other addresses. To notify your own `User`, write a notification in your application and build its email with `ai_bots::SummaryNotification::new(stats).message()`.

## AI agents

With [MCP for Laravel Rust](https://github.com/swissrust/mcp-for-laravel-rust) in your application, Claude Code and other agents can use the package:

```sh
cargo add mcp-for-laravel-rust
laravel mcp:install
```

| Tool | |
| --- | --- |
| `ai_bots_stats` | Which AI bots came by, and how often |
| `ai_bots_detect` | Which AI bot a user agent belongs to |

A caller with a token of its own (`MCP_TOKENS`) needs an ability for these tools: `ai-bots.read` for `ai_bots_stats`, `ai_bots_detect`. The owner of `MCP_TOKEN` and `mcp:serve` at the terminal may call them all.

`mcp:install` also writes a [skill](skills/ai-bots/SKILL.md) that tells coding agents how to use this package.

## License

AI Bots for Laravel Rust is open-source software licensed under the [MIT license](LICENSE.md).
