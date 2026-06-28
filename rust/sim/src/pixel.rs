/// Packed pixel state.
/// Layout: bits 0..10 material_id, 10..22 lifetime, 22..32 temperature.
#[derive(Copy, Clone, Default, Debug, PartialEq, Eq)]
#[repr(transparent)]
pub struct Pixel(pub u32);

impl Pixel {
    pub const EMPTY: Self = Self(0);

    pub fn material_id(self) -> u16 {
        (self.0 & 0x0000_03FF) as u16
    }

    pub fn lifetime(self) -> u16 {
        ((self.0 >> 10) & 0x0000_0FFF) as u16
    }

    pub fn temperature(self) -> u16 {
        ((self.0 >> 22) & 0x0000_03FF) as u16
    }

    pub fn is_empty(self) -> bool {
        self.material_id() == 0
    }

    pub fn with_material(self, m: u16) -> Self {
        Self((self.0 & !0x03FF) | m as u32)
    }

    pub fn with_lifetime(self, lt: u16) -> Self {
        Self((self.0 & !(0x0FFF << 10)) | ((lt as u32) << 10))
    }

    pub fn with_temperature(self, t: u16) -> Self {
        Self((self.0 & !(0x03FF << 22)) | ((t as u32) << 22))
    }

    pub fn with(self, m: u16, lt: u16, t: u16) -> Self {
        Self((m as u32) | ((lt as u32) << 10) | ((t as u32) << 22))
    }

    pub fn to_rgba(self, registry: &crate::registry::MaterialRegistry) -> [u8; 4] {
        if self.is_empty() {
            return [0, 0, 0, 0];
        }
        registry.get(self.material_id()).display_color
    }
}
