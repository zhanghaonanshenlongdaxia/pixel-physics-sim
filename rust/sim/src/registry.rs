use crate::material::MaterialDef;

/// Maps material string ids to compact numeric ids and back.
pub struct MaterialRegistry {
    defs: Vec<MaterialDef>,
    by_name: std::collections::HashMap<String, u16>,
}

impl MaterialRegistry {
    pub fn new(defs: Vec<MaterialDef>) -> Self {
        let mut by_name = std::collections::HashMap::with_capacity(defs.len());
        for (idx, def) in defs.iter().enumerate() {
            // id 0 reserved for empty/air.
            by_name.insert(def.id.clone(), (idx + 1) as u16);
        }
        Self { defs, by_name }
    }

    pub fn id_by_name(&self, name: &str) -> u16 {
        *self.by_name.get(name).unwrap_or(&0)
    }

    pub fn get(&self, id: u16) -> &MaterialDef {
        self.defs.get((id as usize).saturating_sub(1)).unwrap_or_else(|| {
            self.defs.first().expect("registry must contain at least one material")
        })
    }

    pub fn len(&self) -> u16 {
        self.defs.len() as u16
    }
}
