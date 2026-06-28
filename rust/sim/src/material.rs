use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct MaterialDef {
    pub id: String,
    pub display_color: [u8; 4],

    pub density: i32,
    pub state: MaterialState,
    pub gravity: bool,
    pub flow_speed: u8,
    pub dispersion: u8,

    pub ignition_temp: u16,
    pub cooling_rate: u8,
    pub heat_emission: u8,

    pub flammability: u8,
    pub lifetime: u16,
    pub lifetime_on_ignite: u16,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub enum MaterialState {
    Solid,
    Liquid,
    Gas,
}
