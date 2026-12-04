# Changelog

## 2.0.0

- Needs Laravel for Rust 0.2 and MCP for Laravel Rust 2. An application on Laravel for Rust 0.1 stays on version 1 of this package. Nothing else changes: no code or configuration of an application needs to be touched for this package.

All notable changes to this package are documented here. The package follows [semantic versioning](https://semver.org).

## 1.1.1

- `days` of `ai_bots_stats` is declared as a whole number. Before, `2.0` was read as the default without a word.

## 1.1.0

- The tools for agents need an ability from callers with a token of their own: `ai-bots.read` for `ai_bots_stats`, `ai_bots_detect`. Nothing changes for `MCP_TOKEN` and for `mcp:serve`.
- Needs MCP for Laravel Rust 1.2.

## 1.0.1

The first version numbered as stable. An audit of the package found nothing to fix.

## 0.1.0

- Statistics by day: the requests of each bot and how many were refused, kept for 90 days. `ai_bots::stats(days)` reads them.
- `ai-bots:report` shows them, and with `--mail` sends them to the addresses in `AI_BOTS_MAIL_TO`, through the framework's notifications.
- Tools for AI agents through `mcp-for-laravel-rust`: `ai_bots_stats`, `ai_bots_detect`.
- An agent skill, installed by `mcp:install`.
- The first version: `detect` and the list of known AI bots with their operators and purposes, a middleware that logs them and refuses the purposes you block, `robots_txt`, and the `ai-bots:list` and `ai-bots:robots` commands.
