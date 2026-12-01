pub struct Color(wgpu::Color);

impl Color {
    pub fn from_rgb(r: f64, g: f64, b: f64) -> Self {
        Self(wgpu::Color {
            r: Self::linear_to_srgb(r),
            g: Self::linear_to_srgb(g),
            b: Self::linear_to_srgb(b),
            a: 1.0,
        })
    }

    pub fn from_rgba(r: f64, g: f64, b: f64, a: f64) -> Self {
        Self(wgpu::Color {
            r: Self::linear_to_srgb(r),
            g: Self::linear_to_srgb(g),
            b: Self::linear_to_srgb(b),
            a: Self::linear_to_srgb(a),
        })
    }

    pub fn to_wgpu(&self) -> wgpu::Color {
        self.0
    }

    fn linear_to_srgb(c: f64) -> f64 {
        let c = c.clamp(0.0, 1.0);
        if c <= 0.0031308 {
            12.92 * c
        } else {
            1.055 * c.powf(1.0 / 2.4) - 0.055
        }
    }

    fn srgb_to_linear(c: f64) -> f64 {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }

    fn linear_rgb_to_srgb8(rgb: [f64; 3]) -> [u8; 3] {
        rgb.map(|c| (Self::linear_to_srgb(c) * 255.0).round() as u8)
    }
}
