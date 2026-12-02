//! Recognizes the crawlers of AI companies in your
//! [Laravel for Rust](https://github.com/laravel/rust-framework) application.
//!
//! AI companies read the web with three kinds of bots, and you may feel differently about each:
//!
//! - **Training** crawlers collect pages to train models on. You get nothing back.
//! - **Search** crawlers index pages for an AI search engine, which links to you.
//! - **Assistants** fetch one page because a person asked about it just now.
//!
//! The package tells them apart, and lets you decide what each may do.
//!
//! # Getting started
//!
//! Register [`AiBotsServiceProvider`] in `src/app.rs`:
//!
//! ```no_run
//! use laravel::Application;
//!
//! Application::configure().with_providers(|providers| {
//!     providers.add(ai_bots::AiBotsServiceProvider);
//! });
//! ```
//!
//! Out of the box, it logs every AI bot it sees and refuses none. To refuse the ones that
//! train models, set `AI_BOTS_BLOCK=training`.
//!
//! # In your own code
//!
//! ```
//! use ai_bots::Purpose;
//!
//! let bot = ai_bots::detect("Mozilla/5.0 (compatible; GPTBot/1.2; +https://openai.com/gptbot)")
//!     .expect("a known bot");
//!
//! assert_eq!(bot.name, "GPTBot");
//! assert_eq!(bot.operator, "OpenAI");
//! assert_eq!(bot.purpose, Purpose::Training);
//! ```

#![warn(missing_docs)]

mod bots;
mod commands;
mod config;
mod middleware;
mod notification;
mod provider;
mod robots;
mod stats;
mod tools;

pub use bots::{BOTS, Bot, Purpose, detect};
pub use config::AiBotsConfig;
pub use notification::{Recipient, SummaryNotification};
pub use provider::AiBotsServiceProvider;
pub use robots::robots_txt;
pub use stats::{Stats, Visits};

/// Which AI bots came by in the last `days` days, today included. Days are counted in UTC, and
/// kept for 90.
///
/// # Errors
///
/// Fails when [`AiBotsServiceProvider`] isn't registered.
pub async fn stats(days: u64) -> laravel::Result<Stats> {
    Ok(laravel::container::resolve::<stats::Counter>()
        .await?
        .stats(days, 0))
}
