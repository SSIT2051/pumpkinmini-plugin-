use std::sync::Mutex;

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result, Server, TextComponent, World, register_plugin,
    scheduler::schedule_repeating_task,
    scoreboard::{DisplaySlot, NumberFormat, RenderType},
};

const OBJ: &str = "pm_sidebar";
const KILLS: &str = "kills";
const PVP_Y: f64 = 150.0;

static LAST_TOP: Mutex<Vec<String>> = Mutex::new(Vec::new());

struct SidebarPlugin;

fn legacy(s: &str) -> TextComponent {
    TextComponent::from_legacy_string(s)
}

fn world_of(server: &Server) -> Option<World> {
    server
        .get_world_by_name("minecraft:overworld")
        .or_else(|| server.get_world_by_name("overworld"))
        .or_else(|| server.get_world_by_name("world"))
}

fn line(
    sb: &pumpkin_plugin_api::scoreboard::Scoreboard,
    entry: &str,
    order: i32,
    value: Option<&str>,
) {
    let fmt = match value {
        Some(v) => Some(NumberFormat::Fixed(legacy(v))),
        None => Some(NumberFormat::Blank),
    };
    sb.update_score(entry, OBJ, order, fmt);
}

fn update_sidebar(server: &Server) {
    let Some(world) = world_of(server) else { return };
    let sb = world.get_scoreboard();
    if !sb.has_objective(OBJ) {
        sb.add_objective(
            OBJ,
            legacy("§6§l⚔ PUMPKINMINI ⚔"),
            RenderType::Integer,
            None,
        );
    }

    let online = server.get_player_count();
    let mut lobby = 0i32;
    let mut pvp = 0i32;
    let mut names: Vec<String> = Vec::new();
    for p in server.get_all_players() {
        names.push(p.get_name());
        let (_, y, _) = p.get_position();
        if y < PVP_Y { pvp += 1 } else { lobby += 1 }
    }

    let mut kills: Vec<(String, i32)> = if sb.has_objective(KILLS) {
        sb.get_objective_scores(KILLS)
            .into_iter()
            .filter(|(n, _)| names.iter().any(|x| x == n))
            .collect()
    } else {
        Vec::new()
    };
    kills.sort_by(|a, b| b.1.cmp(&a.1));
    let top: Vec<(String, i32)> = kills.into_iter().take(3).collect();

    let title = if pvp > 0 {
        "§c§l⚔ PVP ARENA ⚔"
    } else {
        "§6§l⚔ PUMPKINMINI ⚔"
    };
    sb.update_objective(OBJ, legacy(title), RenderType::Integer, None);

    line(&sb, "§fPlayers Online", 1008, Some(&format!("§a{online}")));
    line(&sb, "§eIn Lobby", 1007, Some(&format!("§e{lobby}")));
    line(&sb, "§cIn PvP", 1006, Some(&format!("§c{pvp}")));
    line(&sb, "§7------------", 1005, None);
    let most = top
        .first()
        .map(|(n, _)| n.clone())
        .unwrap_or_else(|| "-".to_string());
    line(&sb, "§6Most Active", 1004, Some(&format!("§6{most}")));
    line(&sb, "§7------------", 1003, None);
    line(&sb, "§eTop Kills", 1002, None);

    let new_names: Vec<String> = top.iter().map(|(n, _)| n.clone()).collect();
    {
        let mut last = LAST_TOP.lock().unwrap();
        for old in last.iter() {
            if !new_names.contains(old) {
                sb.remove_score(old.as_str(), OBJ);
            }
        }
        *last = new_names;
    }
    for (i, (name, k)) in top.iter().enumerate() {
        let order = 3 - i as i32;
        line(&sb, name, order, Some(&format!("§e{k}")));
    }

    sb.set_display_slot(DisplaySlot::Sidebar, OBJ);
}

impl Plugin for SidebarPlugin {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "pumpkinmini-sidebar".to_string(),
            version: "0.1.0".to_string(),
            authors: vec!["SSIT2051".to_string()],
            description: "Hypixel-style sidebar for PumpkinMini".to_string(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        let server = context.get_server();
        update_sidebar(&server);
        schedule_repeating_task(40, 20, |server| async move {
            update_sidebar(&server);
        });
        Ok(())
    }
}

register_plugin!(SidebarPlugin);
