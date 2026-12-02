use laravel::config::Section;
use laravel::container::Inject;
use laravel::http::{Next, Request, Response, middleware};

use crate::bots::detect;
use crate::config::AiBotsConfig;
use crate::stats::Counter;

/// Logs the AI bot a request comes from, and refuses it when its purpose is blocked.
#[middleware]
pub async fn recognize(
    config: Section<AiBotsConfig>,
    counter: Inject<Counter>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let user_agent = request.header("user-agent").unwrap_or_default().to_owned();

    if let Some(bot) = detect(&user_agent) {
        let refused = config.blocks(bot.purpose) && !config.allows(bot.name);
        tracing::info!(
            target: "ai_bots",
            bot = bot.name,
            operator = bot.operator,
            purpose = bot.purpose.as_str(),
            refused,
            path = request.path(),
            "AI bot"
        );

        counter.count(bot.name, refused);

        if refused {
            laravel::abort!(403);
        }
    } else {
        let lowered = user_agent.to_ascii_lowercase();

        if let Some(part) = config
            .also_blocked()
            .into_iter()
            .find(|part| lowered.contains(part))
        {
            tracing::info!(target: "ai_bots", bot = part, refused = true, path = request.path(), "AI bot");
            counter.count(&part, true);
            laravel::abort!(403);
        }
    }

    let response = next.run(request).await;

    Ok(if config.noai_header {
        response.with_header("x-robots-tag", "noai, noimageai")
    } else {
        response
    })
}
