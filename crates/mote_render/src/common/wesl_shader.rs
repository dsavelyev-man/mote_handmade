use mote_codegen::WeslShader;

pub trait WeslShader {
    fn file_path(&self) -> Option<&'static str>;
    fn to_wgsl(&self) -> &'static str;
}

#[derive(WeslShader)]
#[wesl(path = "asdddasasa")]
pub struct Test {}
