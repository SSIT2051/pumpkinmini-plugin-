# PumpkinMini Sidebar Plugin

A Pumpkin (Minecraft server) WASM plugin that renders a Hypixel-style scoreboard sidebar:

- Players online
- Players in lobby / in PvP
- Most active player
- Top 3 players by kills

Built against `pumpkin:plugin@0.2.0` and **WASI 0.3** (`wasm32-wasip3`), using the
plugin API vendored from Pumpkin tag `0.3.0+26.4-26.70`.

## Build

```bash
rustup target add wasm32-wasip3
cargo build --release --target wasm32-wasip3 -p pumpkinmini-sidebar
```

Output: `target/wasm32-wasip3/release/pumpkinmini_sidebar.wasm`

## Deploy

Copy the `.wasm` into `<server>/plugins/` and restart the server.
Make sure the server config has:

```toml
[plugins]
enabled = true
allow_unsigned = true
```

## Datapack requirement

The plugin reads a `kills` objective:

```mcfunction
scoreboard objectives add kills minecraft.custom:minecraft.player_kills
```

If the objective does not exist, the sidebar still works and just shows no top players.
