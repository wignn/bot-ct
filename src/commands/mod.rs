pub mod clear;
pub mod config_cmd;

use crate::Data;

type Error = Box<dyn std::error::Error + Send + Sync>;
#[allow(dead_code)]
type Context<'a> = poise::Context<'a, Data, Error>;

/// Collect all slash commands into a vec for registration.
pub fn all() -> Vec<poise::Command<Data, Error>> {
    vec![
        clear::clear(),
        config_cmd::botconfig(),
    ]
}
