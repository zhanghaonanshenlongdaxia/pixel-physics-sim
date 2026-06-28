use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Reaction {
    pub name: String,
    pub trigger: ReactionTrigger,
    pub outcome: ReactionOutcome,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReactionTrigger {
    pub self_material: String,
    pub neighbor_material: String,
    pub self_temp_min: Option<u16>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReactionOutcome {
    pub self_to: String,
    pub neighbor_to: String,
    pub chance: u8,
    pub consume_neighbor: bool,
}
