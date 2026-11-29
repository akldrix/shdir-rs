use rust_embed::Embed;

#[derive(Embed)]
#[folder = "templates/"]
pub struct Templates;

#[derive(Embed)]
#[folder = "templates/"]
pub struct StaticFiles;
