# discord-rs-example

[![serenity](https://img.shields.io/badge/serenity-0.12.4-green.svg)](https://github.com/serenity-rs/serenity)
[![poise](https://img.shields.io/badge/poise-0.6.1-green.svg)](https://github.com/serenity-rs/poise)

An example Discord Bot written in [Rust](https://rust-lang.org/) with a custom slash- & optional prefix command and event handler.

## Running the Bot

```bash
DISCORD_TOKEN="your_token_here" \
RUST_LOG=info \
cargo run --release
```

## Environment Variables

| ENV           | Description                                                                                       |
| ------------- | ------------------------------------------------------------------------------------------------- |
| DISCORD_TOKEN | The secret token from the [Discord Developer Portal](https://discord.com/developers/applications) |
| RUST_LOG      | Controls logging verbosity. `info` gives standard updates, `debug` shows detailed event data      |
| PREFIX        | Prefix for text commands (default: `*`)                                                           |

## Commands

- `/stats` - List Bot statistics like uptime and ping.
- `/say` - Let the bot send a message.
- `/register` - Reregister all slash commands.

## Events

- `ready` - Triggers when the bot is online, sets custom status.
- `message` - Triggers when the bot gets mentioned and responds with "Hello!".
