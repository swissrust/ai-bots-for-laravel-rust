use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::config::AiBotsConfig;
use crate::middleware::recognize;
use crate::stats::Counter;

/// Registers the middleware that recognizes AI bots, and the package's commands.
///
/// With `AI_BOTS_ENABLED` off, only the commands are registered.
///
/// ```no_run
/// use laravel::Application;
///
/// Application::configure().with_providers(|providers| {
///     providers.add(ai_bots::AiBotsServiceProvider);
/// });
/// ```
pub struct AiBotsServiceProvider;

impl ServiceProvider for AiBotsServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        crate::tools::register();
        mcp::skill("ai-bots", include_str!("../skills/ai-bots/SKILL.md"));

        let config = app.config().section::<AiBotsConfig>().clone();
        let counter = Counter::new(app.config().app.storage_path(&config.storage));
        app.instance(counter);
        app.ticks().every(WRITE_DOWN_EVERY, write_down).name(TICK);

        if config.enabled {
            // Global, so a refused bot costs no session, no database, and no rendering.
            app.middleware().prepend(recognize);
        }
    }
}

/// The name of the tick that writes down what was counted.
pub(crate) const TICK: &str = "ai-bots:record";
const WRITE_DOWN_EVERY: std::time::Duration = std::time::Duration::from_secs(15);

async fn write_down(counter: laravel::container::Inject<Counter>) -> laravel::Result<()> {
    Ok(counter.write_down()?)
}
