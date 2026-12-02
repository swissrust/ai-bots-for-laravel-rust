use ai_bots::AiBotsServiceProvider;
use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;

const GPTBOT: &str = "Mozilla/5.0 AppleWebKit/537.36 (KHTML, like Gecko; compatible; GPTBot/1.2; +https://openai.com/gptbot)";
const CLAUDEBOT: &str = "Mozilla/5.0 (compatible; ClaudeBot/1.0; +claudebot@anthropic.com)";
const CHATGPT_USER: &str = "Mozilla/5.0 AppleWebKit/537.36 (KHTML, like Gecko); compatible; ChatGPT-User/1.0; +https://openai.com/bot";
const PERPLEXITY: &str =
    "Mozilla/5.0 (compatible; PerplexityBot/1.0; +https://perplexity.ai/perplexitybot)";
const SAFARI: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15";

fn configure(envs: &[(&'static str, &'static str)]) -> ApplicationBuilder {
    let mut all = vec![(
        "APP_KEY",
        "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
    )];
    all.extend_from_slice(envs);

    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs(all)
        .with_providers(|providers| {
            providers.add(AiBotsServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/", welcome);
            });
        })
}

async fn welcome() -> &'static str {
    "Welcome"
}

fn create() -> Application {
    configure(&[]).create()
}

fn refusing_training() -> Application {
    configure(&[
        ("AI_BOTS_BLOCK", "training"),
        ("AI_BOTS_ALLOW", "ClaudeBot"),
        ("AI_BOTS_ALSO_BLOCK", "NewCrawler, OtherBot"),
        ("AI_BOTS_NOAI_HEADER", "true"),
    ])
    .create()
}

fn refusing_all() -> Application {
    configure(&[("AI_BOTS_BLOCK", "all")]).create()
}

fn turned_off() -> Application {
    configure(&[("AI_BOTS_ENABLED", "false"), ("AI_BOTS_BLOCK", "all")]).create()
}

#[laravel::test(app = create)]
async fn no_bot_is_refused_until_you_say_so(app: Application) {
    app.get("/").header("user-agent", GPTBOT).await.assert_ok();
    app.get("/")
        .header("user-agent", SAFARI)
        .await
        .assert_ok()
        .assert_header_missing("x-robots-tag");
}

#[laravel::test(app = refusing_training)]
async fn training_bots_are_refused_and_the_others_are_not(app: Application) {
    app.get("/")
        .header("user-agent", GPTBOT)
        .await
        .assert_forbidden();
    app.get("/nothing-here")
        .header("user-agent", GPTBOT)
        .await
        .assert_forbidden();

    app.get("/")
        .header("user-agent", CHATGPT_USER)
        .await
        .assert_ok();
    app.get("/")
        .header("user-agent", PERPLEXITY)
        .await
        .assert_ok();
    app.get("/").header("user-agent", SAFARI).await.assert_ok();
    app.get("/").await.assert_ok();
}

#[laravel::test(app = refusing_training)]
async fn an_allowed_bot_passes_and_an_added_one_is_refused(app: Application) {
    app.get("/")
        .header("user-agent", CLAUDEBOT)
        .await
        .assert_ok();
    app.get("/")
        .header("user-agent", "Mozilla/5.0 (compatible; newcrawler/2.0)")
        .await
        .assert_forbidden();
}

#[laravel::test(app = refusing_training)]
async fn responses_can_say_noai(app: Application) {
    app.get("/")
        .header("user-agent", SAFARI)
        .await
        .assert_ok()
        .assert_header("x-robots-tag", "noai, noimageai");
}

#[laravel::test(app = refusing_all)]
async fn every_purpose_can_be_refused(app: Application) {
    for user_agent in [GPTBOT, CLAUDEBOT, CHATGPT_USER, PERPLEXITY] {
        app.get("/")
            .header("user-agent", user_agent)
            .await
            .assert_forbidden();
    }

    app.get("/").header("user-agent", SAFARI).await.assert_ok();
}

#[laravel::test(app = turned_off)]
async fn nothing_is_refused_when_the_package_is_turned_off(app: Application) {
    app.get("/").header("user-agent", GPTBOT).await.assert_ok();
}

#[laravel::test(app = refusing_training)]
async fn the_commands_show_the_bots_and_the_rules(app: Application) {
    app.command("ai-bots:list")
        .await
        .assert_successful()
        .assert_output_contains("GPTBot")
        .assert_output_contains("refused")
        .assert_output_contains("robots.txt only");

    app.command("ai-bots:robots")
        .await
        .assert_successful()
        .assert_output_contains("User-agent: GPTBot")
        .assert_output_contains("User-agent: Google-Extended")
        .assert_output_contains("Disallow: /")
        .assert_output_missing("ChatGPT-User");
    app.command("ai-bots:robots --purposes all")
        .await
        .assert_successful()
        .assert_output_contains("ChatGPT-User");
    app.command("ai-bots:robots --purposes everything")
        .await
        .assert_exit_code(1);
}
