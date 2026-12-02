use ai_bots::{AiBotsServiceProvider, SummaryNotification};
use laravel::notification;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn configure(test: &'static str) -> Application {
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("storage")
        .join(test);
    let _ = std::fs::remove_dir_all(&directory);

    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            (
                "APP_KEY",
                "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
            ),
            ("APP_NAME", "Shop"),
            ("AI_BOTS_STORAGE", test),
            ("AI_BOTS_BLOCK", "training"),
            ("AI_BOTS_MAIL_TO", "web@shop.example"),
            ("MCP_TOKEN", "agent-agent-agent-agent-agent-agent"),
        ])
        .with_providers(|providers| {
            providers.add(AiBotsServiceProvider);
            providers.add(mcp::McpServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/", async || "Welcome");
            });
        })
        .create()
}

fn counting() -> Application {
    configure("agents-counting")
}

fn mailing() -> Application {
    configure("agents-mailing")
}

fn quiet() -> Application {
    configure("agents-quiet")
}

async fn tool(app: &Application, name: &str, arguments: Value) -> Value {
    let answer: Value = app
        .post("/api/mcp")
        .header("authorization", "Bearer agent-agent-agent-agent-agent-agent")
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": name, "arguments": arguments } }))
        .await
        .assert_ok()
        .json();

    answer["result"].clone()
}

async fn visits(app: &Application) {
    app.get("/")
        .header(
            "user-agent",
            "Mozilla/5.0 (compatible; GPTBot/1.2; +https://openai.com/gptbot)",
        )
        .await
        .assert_forbidden();
    app.get("/")
        .header(
            "user-agent",
            "Mozilla/5.0 (compatible; GPTBot/1.2; +https://openai.com/gptbot)",
        )
        .await
        .assert_forbidden();
    app.get("/")
        .header("user-agent", "Mozilla/5.0 (compatible; PerplexityBot/1.0)")
        .await
        .assert_ok();
    app.get("/")
        .header("user-agent", "Mozilla/5.0 (Macintosh) Safari/605.1.15")
        .await
        .assert_ok();
}

#[laravel::test(app = counting)]
async fn the_bots_that_came_by_are_counted_and_told_to_agents(app: Application) {
    visits(&app).await;

    let stats = tool(&app, "ai_bots_stats", json!({ "days": 1 })).await;
    let detected = tool(
        &app,
        "ai_bots_detect",
        json!({ "user_agent": "ClaudeBot/1.0" }),
    )
    .await;

    let stats = &stats["structuredContent"];
    assert_eq!(stats["requests"], 3);
    assert_eq!(stats["refused"], 2);
    assert_eq!(
        stats["bots"][0],
        json!({ "bot": "GPTBot", "requests": 2, "refused": 2 })
    );
    assert_eq!(stats["bots"][1]["bot"], "PerplexityBot");
    assert_eq!(detected["structuredContent"]["operator"], "Anthropic");
}

#[laravel::test(app = mailing)]
async fn the_summary_is_printed_and_mailed(app: Application) {
    let notifications = notification::fake();
    visits(&app).await;

    let report = app.command("ai-bots:report --days 7 --mail").await;

    report.assert_successful();
    report.assert_output_contains("GPTBot");
    notifications.assert_sent_times::<SummaryNotification>(1);
    notifications.assert_sent_where::<SummaryNotification>(|sent| {
        let mail = sent.mail().expect("an email");

        mail.subject().starts_with("[Shop] AI bots, ")
            && mail
                .subject()
                .ends_with("3 requests from 2 bots, 2 refused")
            && mail
                .text()
                .is_some_and(|text| text.contains("GPTBot (OpenAI)"))
            && mail
                .html()
                .is_some_and(|html| html.contains("PerplexityBot"))
    });
}

#[laravel::test(app = quiet)]
async fn a_quiet_day_is_not_mailed_when_asked_not_to(app: Application) {
    let notifications = notification::fake();

    let report = app
        .command("ai-bots:report --yesterday --mail --unless-quiet")
        .await;

    report.assert_successful();
    report.assert_output_contains("No AI bot came by");
    notifications.assert_nothing_sent();
}

#[laravel::test(app = quiet)]
async fn what_was_counted_is_written_down_by_the_tick(app: Application) {
    visits(&app).await;

    app.tick("ai-bots:record").await.expect("written");

    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("storage/agents-quiet");
    assert_eq!(
        std::fs::read_dir(directory).expect("the directory").count(),
        1
    );
}
