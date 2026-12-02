use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::config::AiBotsConfig;
use crate::middleware::recognize;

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

        if app.config().section::<AiBotsConfig>().enabled {
            // Global, so a refused bot costs no session, no database, and no rendering.
            app.middleware().prepend(recognize);
        }
    }
}
