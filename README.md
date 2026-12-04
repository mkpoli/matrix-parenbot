# matrix-parenbot

A lightweight, general-purpose Matrix bot in Rust that closes unmatched parentheses and brackets with kaomoji.

```text
<alice>    补全我啊(
<parenbot> ) (੭ꐦ •̀Д•́ )੭

<alice>    ([)
<parenbot> (╯°□°）╯ ]
```

## Features

- **Wide Unicode bracket support**: pairs from Latin, fullwidth CJK, mathematical, quotation, and ornamental brackets.
- **Multiple kaomoji variants**: chooses from curated pools for cleanly unclosed brackets (e.g. `○(￣□￣○)`, `○(￣^￣○)`, `(੭ꐦ •̀Д•́ )੭`, `(╯°□°）╯`) and mismatched nesting (e.g. `(╯°□°）╯ )`, `(੭ꐦ •̀Д•́ )੭ )`), customizable via TOML.
- **Lightweight Matrix Client-Server API**: talks directly to `/_matrix/client/v3/sync` over `reqwest` + `tokio` (unencrypted rooms, tiny binary, no homeserver admin registration required).
- **Chat-aware filtering**: strips Matrix rich-reply fallbacks (`> ...`), URLs, Markdown code spans/blocks, ASCII emoticons (`:)`, `:(`), and curly apostrophes (`don’t`).

## Quick start

1. Copy [`config.example.toml`](config.example.toml) to `config.toml` and fill in your homeserver and bot credentials.
2. Run:

```sh
cargo run --release -- --config ./config.toml
```

Or build and run with Docker:

```sh
docker build -t matrix-parenbot:local .
docker run --rm -v "$PWD/data:/data" matrix-parenbot:local --config /data/config.toml
```

## Lineage & references

This project carries the classic parenbot tradition to Matrix, referencing:

- [scturtle/parenbot](https://github.com/scturtle/parenbot) — original IRC bot in Haskell (孤独左括号补完计划, `○(￣□￣○)`)
- [shouya/parenbot](https://github.com/shouya/parenbot) & [shouya/parenbot-ex](https://github.com/shouya/parenbot-ex) — Twitter bots in Haskell and Elixir
- [Nat-Lab/parenbot-telegram](https://github.com/Nat-Lab/parenbot-telegram) — Telegram bot in Python (expanded Unicode brackets and mismatched `(╯°□°）╯` variant)
- [xiaq/parenbot](https://github.com/xiaq/parenbot) — Telegram bot in Go (tolerant stack matching and `○(￣^￣○)`)

## License

[MIT](LICENSE)
