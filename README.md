# AI Bots for Laravel Rust

[![crates.io](https://img.shields.io/crates/v/ai-bots-for-laravel-rust.svg)](https://crates.io/crates/ai-bots-for-laravel-rust)
[![docs.rs](https://img.shields.io/docsrs/ai-bots-for-laravel-rust)](https://docs.rs/ai-bots-for-laravel-rust)
[![tests](https://github.com/swissrust/ai-bots-for-laravel-rust/actions/workflows/tests.yml/badge.svg)](https://github.com/swissrust/ai-bots-for-laravel-rust/actions/workflows/tests.yml)
[![license](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE.md)

Recognizes the crawlers of AI companies in your [Laravel for Rust](https://github.com/laravel/rust-framework) application, and lets you decide what they may do.

You publish a blog, a shop, or documentation. GPTBot, ClaudeBot, and Bytespider fetch every page of it to train models, and nothing in your application tells you so, let alone lets you decide. Blocking "AI" as a whole is the wrong answer for most sites, because the same companies run the bots that make you findable in their answers.

AI companies read the web with three kinds of bots, and you may feel differently about each:

| Purpose | What the bot does | Examples |
| --- | --- | --- |
| `training` | Collects pages to train models on. You get nothing back. | GPTBot, ClaudeBot, CCBot, Bytespider, Meta-ExternalAgent |
| `search` | Indexes pages for an AI search engine, which links to you. | OAI-SearchBot, PerplexityBot, Claude-SearchBot |
| `assistant` | Fetches one page because a person asked about it just now. | ChatGPT-User, Claude-User, Perplexity-User |

Most sites that mind being trained on still want to be found and quoted. So the package tells the three apart. One line refuses the bots that train, and lets the others through:

```ini
AI_BOTS_BLOCK=training
```

GPTBot and ChatGPT-User then ask for the same page. The log, under the target `ai_bots`:

```text
2026-12-03T19:35:14.376433Z  INFO request{id="231dc86e33d145f292e05cee76839a68" method="GET" path="/blog/sourdough"}: ai_bots: AI bot bot="GPTBot" operator="OpenAI" purpose="training" refused=true path="/blog/sourdough"
2026-12-03T19:35:14.378469Z  INFO request{id="249fdfe8e90fc260d2ad585e94be84e7" method="GET" path="/blog/sourdough"}: ai_bots: AI bot bot="ChatGPT-User" operator="OpenAI" purpose="assistant" refused=false path="/blog/sourdough"
```

GPTBot got `403 Forbidden` before a session was started or a query was run. ChatGPT-User, which fetched the page because somebody asked ChatGPT about sourdough, got the page. Both are counted, so `ai-bots:report` tells you at the end of the week who came by and how often:

```text
AI bots, 2026-11-27 to 2026-12-03 (UTC)

┌───────────────┬──────────┬─────────┐
│ Bot           ┆ Requests ┆ Refused │
╞═══════════════╪══════════╪═════════╡
│ GPTBot        ┆ 6        ┆ 6       │
│ ChatGPT-User  ┆ 3        ┆ 0       │
│ ClaudeBot     ┆ 3        ┆ 3       │
│ PerplexityBot ┆ 2        ┆ 0       │
└───────────────┴──────────┴─────────┘
```

By hand, this is a list of some thirty user agents in your web server's configuration, sorted by what each bot is for, and kept up to date as companies add and rename bots. Here the list comes with the package, each bot has its purpose, and `ai-bots:robots` prints the matching `robots.txt` rules, with the names for Google and Apple that can't be refused any other way.

It recognizes bots that say who they are. A crawler that calls itself a browser isn't found: see [what it can't do](#what-it-cant-do).

Three packages cover neighbouring needs, alone or together:

| Need | Package |
| --- | --- |
| Check your own application: vulnerable dependencies, unsafe settings, exposed files | [Security for Laravel Rust](https://github.com/swissrust/security-for-laravel-rust) |
| Refuse attackers at request time: scanners, attacks in the URL, block lists | [Firewall for Laravel Rust](https://github.com/swissrust/firewall-for-laravel-rust) |
| Recognize the crawlers of AI companies, count them, and refuse the ones you choose | [AI Bots for Laravel Rust](https://github.com/swissrust/ai-bots-for-laravel-rust) |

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
| `AI_BOTS_ENABLED` | `true` | Whether requests are looked at. Off, nothing is logged, counted, or refused. |
| `AI_BOTS_BLOCK` | | Which bots get `403 Forbidden`, by purpose, separated by commas: `training`, `search`, `assistant`, or `all`. |
| `AI_BOTS_ALLOW` | | Bots that are never refused, by name, such as `ClaudeBot`. |
| `AI_BOTS_ALSO_BLOCK` | | Parts of user agents to refuse, separated by commas, for bots the package doesn't know yet. Only looked at when the package doesn't recognize the user agent. |
| `AI_BOTS_NOAI_HEADER` | `false` | Adds `X-Robots-Tag: noai, noimageai` to every response. No standard defines the header, and only some crawlers read it. |
| `AI_BOTS_STORAGE` | `ai-bots` | Where the statistics are kept, relative to the storage directory. |
| `AI_BOTS_MAIL_TO` | | Who receives the report of `ai-bots:report --mail`, separated by commas. |

A typical choice: refuse the bots that train, except one you have an agreement with, and also refuse a new one the package doesn't know yet:

```ini
AI_BOTS_BLOCK=training
AI_BOTS_ALLOW=ClaudeBot
AI_BOTS_ALSO_BLOCK=NewCrawler
```

`AI_BOTS_ALSO_BLOCK` can't refuse a bot the package knows: a user agent the package recognizes is judged by its purpose and by `AI_BOTS_ALLOW` alone. A match is case-insensitive, and is logged and counted under the part in lower case, here `newcrawler`.

`ai-bots:list` shows every bot the package knows, and what your configuration does with it. With the three lines above, it starts like this:

```shell
laravel ai-bots:list
```

```text
┌──────────────────────────────┬────────────────────────┬───────────┬─────────────────┐
│ Bot                          ┆ Operator               ┆ Purpose   ┆ Requests are    │
╞══════════════════════════════╪════════════════════════╪═══════════╪═════════════════╡
│ GPTBot                       ┆ OpenAI                 ┆ training  ┆ refused         │
│ OAI-SearchBot                ┆ OpenAI                 ┆ search    ┆ logged          │
│ ChatGPT-User                 ┆ OpenAI                 ┆ assistant ┆ logged          │
│ ClaudeBot                    ┆ Anthropic              ┆ training  ┆ logged          │
│ Claude-SearchBot             ┆ Anthropic              ┆ search    ┆ logged          │
│ Claude-User                  ┆ Anthropic              ┆ assistant ┆ logged          │
│ anthropic-ai                 ┆ Anthropic              ┆ training  ┆ refused         │
│ Claude-Web                   ┆ Anthropic              ┆ training  ┆ refused         │
│ Google-Extended              ┆ Google                 ┆ training  ┆ robots.txt only │
│ Applebot-Extended            ┆ Apple                  ┆ training  ┆ robots.txt only │
```

The table goes on for all 31 bots. `robots.txt only` marks the two names that no request carries: see the next section.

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
User-agent: anthropic-ai
User-agent: Claude-Web
User-agent: Google-Extended
User-agent: Applebot-Extended
User-agent: Meta-ExternalAgent
User-agent: FacebookBot
User-agent: CCBot
User-agent: Bytespider
User-agent: Amazonbot
User-agent: cohere-training-data-crawler
User-agent: Diffbot
User-agent: AI2Bot
User-agent: Omgilibot
User-agent: Omgili
User-agent: ImagesiftBot
User-agent: Timpibot
User-agent: PanguBot
User-agent: img2dataset
Disallow: /
```

The command prints the rules for the bots that train, whatever `AI_BOTS_BLOCK` says. `--purposes training,search` or `--purposes all` asks more of them. To serve the rules from a route instead, so that they follow the package's list when you update it, `ai_bots::robots_txt` returns them as text:

```rust
use ai_bots::Purpose;

async fn robots() -> String {
    format!(
        "User-agent: *\nDisallow: /admin\n\n{}",
        ai_bots::robots_txt(&[Purpose::Training])
    )
}
```

```rust
route.get("/robots.txt", robots);
```

## In your own code

`ai_bots::detect` tells which bot a user agent belongs to. This handler serves assistants the article alone, without the comments under it:

```rust
use ai_bots::Purpose;
use laravel::http::Request;

async fn article(request: Request) -> &'static str {
    match ai_bots::detect(request.header("user-agent").unwrap_or_default()) {
        // For ChatGPT-User: bot.name is "ChatGPT-User", bot.operator is "OpenAI".
        Some(bot) if bot.purpose == Purpose::Assistant => "The article.",
        _ => "The article, and the comments under it.",
    }
}
```

`detect` returns `None` for a browser, for a search engine such as Googlebot, and for a bot the package doesn't know. `ai_bots::BOTS` is the whole list.

Use it to count AI traffic, to serve a lighter page, or to set another cache policy. Whatever you do must be harmless when the name is a lie, because anyone can send `ChatGPT-User` as a user agent. Never give a bot what an ordinary visitor wouldn't get, such as the text behind a paywall.

## Statistics

Every recognized bot is counted by day, with how many of its requests were refused:

```sh
laravel ai-bots:report --days 7
laravel ai-bots:report --days 7 --json
```

The first prints the table shown at the top. With `--json`, the same week looks like this, with the bots in the order of their names:

```json
{
  "from": "2026-11-27",
  "to": "2026-12-03",
  "bots": {
    "ChatGPT-User": {
      "requests": 3,
      "refused": 0
    },
    "ClaudeBot": {
      "requests": 3,
      "refused": 3
    },
    "GPTBot": {
      "requests": 6,
      "refused": 6
    },
    "PerplexityBot": {
      "requests": 2,
      "refused": 0
    }
  }
}
```

`--days` sums that many days, and ends with today. `--yesterday` ends with yesterday instead. Without `--days`, the report covers one day.

In code:

```rust
let week = ai_bots::stats(7).await?;

week.requests();  // 14, from all bots
week.refused();   // 9
week.busiest();   // [("GPTBot", Visits { requests: 6, refused: 6 }), ("ChatGPT-User", Visits { requests: 3, refused: 0 }), ...]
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
| `ai_bots_stats` | Which AI bots came by in the last `days` (7 by default, 90 at most), how often, and how many requests were refused |
| `ai_bots_detect` | Which AI bot a `user_agent` belongs to, who runs it, and its purpose |

A caller with a token of its own (`MCP_TOKENS`) needs the ability `ai-bots.read` for both tools. The owner of `MCP_TOKEN` and `mcp:serve` at the terminal need none.

`mcp:install` also writes a [skill](skills/ai-bots/SKILL.md) that tells coding agents how to use this package.

## What it can't do

- **A user agent is whatever the sender writes.** A crawler that calls itself Safari isn't recognized, and the companies that ignore `robots.txt` are the ones that do this. The package handles the bots that say who they are, which are the large ones. For the rest, see [Firewall for Laravel Rust](https://github.com/swissrust/firewall-for-laravel-rust).
- **Anyone may claim to be a bot.** The package doesn't check that a request named GPTBot comes from OpenAI's addresses. For refusing, that doesn't matter: whoever lies gets less. Don't *grant* anything on the name alone.
- **The list ages.** New bots appear every few months. The list holds the ones their operators documented when this version was released; refuse newer ones with `AI_BOTS_ALSO_BLOCK`, and update the package.
- **A refused request still reaches your application.** It costs no session, no database, and no rendering, but against a crawler that hammers a site, block at the network in front of it too.

## License

AI Bots for Laravel Rust is open-source software licensed under the [MIT license](LICENSE.md).
