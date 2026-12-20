use pumpkin_plugin_api::{
    Context, ItemStack, ItemStackExt, PersistentDataHolder, Plugin, PluginMetadata, Server,
    command::{Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    events::{EventHandler, EventPriority, EventRef, PlayerItemConsumeEvent},
    host::status_effect::{StatusEffectInstance, StatusEffectType},
    permission::{Permission, PermissionDefault, PermissionLevel},
    recipe::{RecipeCategory, ShapelessRecipeBuilder},
    register_plugin,
    text::{NamedColor, TextComponent},
};

#[derive(Clone, Copy)]
enum KisielKind {
    Food,
    Block,
}

impl KisielKind {
    fn registry_id(self) -> &'static str {
        match self {
            Self::Food => "minecraft:honey_bottle",
            Self::Block => "minecraft:honey_block",
        }
    }

    fn marker(self) -> &'static str {
        match self {
            Self::Food => "food",
            Self::Block => "block",
        }
    }

    fn display_name(self) -> &'static str {
        match self {
            Self::Food => "Kisiel aux fruits",
            Self::Block => "Bloc de Kisiel",
        }
    }

    fn color(self) -> NamedColor {
        match self {
            Self::Food => NamedColor::LightPurple,
            Self::Block => NamedColor::Gold,
        }
    }

    fn lore(self) -> &'static [&'static str] {
        match self {
            Self::Food => &[
                "Dessert polonais aux fruits et a la fécule",
                "Restaure la faim et retire le poison",
                "Donne Regeneration I pendant 5 secondes",
            ],
            Self::Block => &[
                "Dessert polonais gelifie aux fruits",
                "Ralentit les entites et amortit les chutes",
                "Adhesif comme un bloc de miel",
            ],
        }
    }
}

async fn kisiel_stack(kind: KisielKind, count: u8) -> ItemStack {
    let stack = ItemStack::of(kind.registry_id(), count);
    stack
        .set_custom_name(Some(
            TextComponent::text(kind.display_name()).color_named(kind.color()),
        ))
        .await;
    stack
        .set_lore(
            kind.lore()
                .iter()
                .map(|line| TextComponent::text(*line).color_named(NamedColor::Gray))
                .collect(),
        )
        .await;
    stack.set_string("kisiel", "kind", kind.marker()).await;
    stack
}

async fn is_kisiel(stack: &ItemStack, kind: KisielKind) -> bool {
    stack.get_registry_key().await == kind.registry_id()
        && stack.get_string("kisiel", "kind").await.as_deref() == Some(kind.marker())
}

struct GiveExecutor(KisielKind);

impl CommandHandler for GiveExecutor {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        let Some(player) = sender.as_player() else {
            sender.send_error(TextComponent::text(
                "Cette commande est reserved aux joueurs.",
            ));
            return Ok(0);
        };
        let kind = self.0;
        let stack = kisiel_stack(kind, 1).await;
        let leftover = player.get_inventory().give_item(stack, true).await;
        if leftover.is_some() {
            sender.send_error(TextComponent::text("Impossible de donner l'objet Kisiel."));
            return Ok(0);
        }
        sender.send_message(
            TextComponent::text("Un element Kisiel vous a ete donne.")
                .color_named(NamedColor::Green),
        );
        Ok(1)
    }
}

struct ConsumeExecutor;

impl EventHandler<PlayerItemConsumeEvent> for ConsumeExecutor {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerItemConsumeEvent>) {
        let Ok(data) = event.get() else {
            return;
        };
        if data.item_name != "minecraft:honey_bottle" && data.item_name != "honey_bottle" {
            return;
        }
        let player = data.player;
        let inventory = player.get_inventory();
        let main_hand = inventory.get_main_hand();
        let off_hand = inventory.get_off_hand();
        let mut custom_food = false;
        if let Some(stack) = main_hand {
            custom_food |= is_kisiel(&stack, KisielKind::Food).await;
        }
        if let Some(stack) = off_hand {
            custom_food |= is_kisiel(&stack, KisielKind::Food).await;
        }
        if !custom_food {
            return;
        }
        player.remove_effect(StatusEffectType::Poison);
        player
            .add_effect(StatusEffectInstance {
                effect_type: StatusEffectType::Regeneration,
                duration: 100,
                amplifier: 0,
                ambient: false,
                show_particles: true,
                show_icon: true,
            })
            .await;
        player.send_health();
    }
}

async fn register_recipes(context: &Context) -> pumpkin_plugin_api::Result<()> {
    ShapelessRecipeBuilder::new("kisiel:food", kisiel_stack(KisielKind::Food, 1).await)
        .ingredients([
            "minecraft:apple",
            "minecraft:sugar",
            "minecraft:potato",
            "minecraft:glass_bottle",
        ])
        .category(RecipeCategory::Food)
        .register_to_context(context)
        .await
        .map_err(|error| error.to_string())?;
    ShapelessRecipeBuilder::new("kisiel:block", kisiel_stack(KisielKind::Block, 1).await)
        .ingredients([
            "minecraft:honey_block",
            "minecraft:apple",
            "minecraft:sugar",
            "minecraft:potato",
        ])
        .category(RecipeCategory::Blocks)
        .register_to_context(context)
        .await
        .map_err(|error| error.to_string())?;
    Ok(())
}

struct KisielPlugin;

impl Plugin for KisielPlugin {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "kisiel-pumpkin".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: vec!["Vibe Code".into()],
            description: "Kisiel food and honey-like block compatibility content for PumpkinMC"
                .into(),
            dependencies: vec![],
            permissions: vec![],
        }
    }

    async fn on_load(&self, context: Context) -> pumpkin_plugin_api::Result<()> {
        context.register_permission(&Permission {
            node: "kisiel-pumpkin:give".to_string(),
            description: "Allows giving Kisiel food and blocks".to_string(),
            default: PermissionDefault::Op(PermissionLevel::Two),
            children: vec![],
        })?;
        let command = Command::new(&["kisiel".to_string()], "Donne du Kisiel.")
            .then(CommandNode::literal("food").execute(GiveExecutor(KisielKind::Food)))
            .then(CommandNode::literal("block").execute(GiveExecutor(KisielKind::Block)));
        context
            .register_command(command, "kisiel-pumpkin:give".to_string())
            .await;
        register_recipes(&context).await?;
        context.register_event_handler::<PlayerItemConsumeEvent, _>(
            ConsumeExecutor,
            EventPriority::Normal,
            false,
        );
        tracing::info!("Kisiel plugin loaded");
        Ok(())
    }

    async fn on_unload(&self, _context: Context) -> pumpkin_plugin_api::Result<()> {
        tracing::info!("Kisiel plugin unloaded");
        Ok(())
    }
}

register_plugin!(KisielPlugin);

#[cfg(test)]
mod tests {
    use super::KisielKind;

    #[test]
    fn content_ids_and_markers_are_distinct() {
        assert_eq!(KisielKind::Food.registry_id(), "minecraft:honey_bottle");
        assert_eq!(KisielKind::Block.registry_id(), "minecraft:honey_block");
        assert_ne!(KisielKind::Food.marker(), KisielKind::Block.marker());
    }
}
