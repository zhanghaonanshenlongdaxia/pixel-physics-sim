use crate::material::MaterialDef;
use crate::reaction::Reaction;

pub fn load_materials_ron(source: &str) -> Result<Vec<MaterialDef>, ron::error::SpannedError> {
    ron::de::from_str(source)
}

pub fn load_reactions_ron(source: &str) -> Result<Vec<Reaction>, ron::error::SpannedError> {
    ron::de::from_str(source)
}
