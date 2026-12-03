//! What AI agents can do with the package, through the application's MCP server.

use mcp::Tool;
use serde_json::json;

pub(crate) fn register() {
    mcp::register(
        Tool::new(
            "ai_bots_stats",
            "Which AI bots (crawlers that collect training data, AI search engines, and assistants that fetch \
             pages for their users) visited the application, how many requests each sent, and how many were refused.",
        )
        .optional_integer("days", "How many days to sum, ending today. 7 when left out, 90 at most. Days are counted in UTC.")
        .requires("ai-bots.read")
        .handle(|arguments| async move {
            let stats = crate::stats(arguments["days"].as_u64().unwrap_or(7)).await.map_err(|error| error.to_string())?;
            let bots: Vec<_> = stats
                .busiest()
                .into_iter()
                .map(|(name, visits)| json!({ "bot": name, "requests": visits.requests, "refused": visits.refused }))
                .collect();

            Ok(json!({ "from": stats.from, "to": stats.to, "requests": stats.requests(), "refused": stats.refused(), "bots": bots }))
        }),
    );

    mcp::register(
        Tool::new("ai_bots_detect", "Tells which AI bot a user agent belongs to, who runs it, and why it reads pages.")
            .text("user_agent", "The request's User-Agent header.")
            .requires("ai-bots.read")
            .handle(|arguments| async move {
                Ok(match crate::detect(arguments["user_agent"].as_str().unwrap_or_default()) {
                    Some(bot) => json!({ "ai_bot": true, "name": bot.name, "operator": bot.operator, "purpose": bot.purpose.as_str() }),
                    None => json!({ "ai_bot": false }),
                })
            }),
    );
}
