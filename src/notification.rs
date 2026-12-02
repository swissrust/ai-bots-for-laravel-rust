use laravel::mail::{Address, Message};
use laravel::notification;
use laravel::notification::ReceivesMail;

use crate::stats::Stats;

/// Someone who receives the summary by email.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recipient {
    /// The email address.
    pub email: String,
}

impl Recipient {
    /// A recipient with an email address.
    pub fn new(email: impl Into<String>) -> Self {
        Self {
            email: email.into(),
        }
    }
}

impl ReceivesMail for Recipient {
    fn mail_address(&self) -> Option<Address> {
        Some(Address::new(&self.email))
    }
}

/// Which AI bots came by, as a notification for [`Recipient`]s.
///
/// To notify a type of your own, such as your `User`, write a notification in your application
/// and build its email with [`SummaryNotification::message`].
#[derive(Debug, Clone)]
pub struct SummaryNotification {
    /// Which bots came by.
    pub stats: Stats,
    /// The application's name, for the subject. The default is `APP_NAME`.
    pub application: String,
}

impl SummaryNotification {
    /// A notification about the AI bots that visited this application.
    pub fn new(stats: Stats) -> Self {
        Self {
            stats,
            application: laravel::config::config().app.name.clone(),
        }
    }

    /// The summary as an email, with a text and an HTML body. It has no recipient yet.
    pub fn message(&self) -> Message {
        Message::new()
            .subject(self.subject())
            .text(self.text())
            .html(self.html())
    }

    fn subject(&self) -> String {
        match self.stats.is_quiet() {
            true => format!(
                "[{}] AI bots, {}: none came by",
                self.application,
                self.stats.span()
            ),
            false => format!(
                "[{}] AI bots, {}: {} requests from {} bots, {} refused",
                self.application,
                self.stats.span(),
                self.stats.requests(),
                self.stats.bots.len(),
                self.stats.refused()
            ),
        }
    }

    fn rows(&self) -> Vec<(String, String, u64, u64)> {
        self.stats
            .busiest()
            .into_iter()
            .map(|(name, visits)| {
                let operator = crate::BOTS
                    .iter()
                    .find(|bot| bot.name == name)
                    .map_or("", |bot| bot.operator);

                (
                    name.to_owned(),
                    operator.to_owned(),
                    visits.requests,
                    visits.refused,
                )
            })
            .collect()
    }

    fn text(&self) -> String {
        if self.stats.is_quiet() {
            return format!("No AI bot came by, {} (UTC).\n", self.stats.span());
        }

        let mut text = format!(
            "AI bots, {} (UTC)\n\nRequests  Refused  Bot\n",
            self.stats.span()
        );
        for (name, operator, requests, refused) in self.rows() {
            let by = if operator.is_empty() {
                String::new()
            } else {
                format!(" ({operator})")
            };
            text.push_str(&format!("{requests:>8}  {refused:>7}  {name}{by}\n"));
        }

        text
    }

    fn html(&self) -> String {
        let cell = "padding:6px 14px 6px 0;border-bottom:1px solid #d1d9e0";
        let mut html = format!(
            "<div style=\"font-family:-apple-system,'Segoe UI',Helvetica,Arial,sans-serif;font-size:15px;line-height:1.5;color:#1f2328;max-width:680px\">\
             <p style=\"font-size:17px;margin:0 0 20px\"><strong>AI bots, {} (UTC)</strong></p>",
            escaped(&self.stats.span())
        );

        if self.stats.is_quiet() {
            html.push_str("<p>None came by.</p></div>");
            return html;
        }

        html.push_str(&format!(
            "<table style=\"border-collapse:collapse\"><tr><th style=\"{cell};text-align:right\">Requests</th><th style=\"{cell};text-align:right\">Refused</th><th style=\"{cell};text-align:left\">Bot</th><th style=\"{cell};text-align:left\">Operator</th></tr>"
        ));
        for (name, operator, requests, refused) in self.rows() {
            html.push_str(&format!(
                "<tr><td style=\"{cell};text-align:right\">{requests}</td><td style=\"{cell};text-align:right\">{refused}</td><td style=\"{cell}\"><strong>{}</strong></td><td style=\"{cell}\">{}</td></tr>",
                escaped(&name),
                escaped(&operator)
            ));
        }
        html.push_str("</table></div>");
        html
    }
}

#[notification]
impl SummaryNotification {
    fn mail(&self, _recipient: &Recipient) -> Message {
        self.message()
    }
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
