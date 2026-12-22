use std::io::Read;

use ratatui::style::Color;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Config {
    pub theme: Theme,
}

#[derive(Deserialize)]
pub struct Theme {
    pub comment: Color,
    pub string: Color,
    pub regexp: Color,
    pub number: Color,

    pub keyword: Color,
    pub modifier: Color,
    pub operator: Color,
    pub r#macro: Color,
    pub decorator: Color,

    pub namespace: Color,
    pub r#type: Color,
    pub class: Color,
    pub r#struct: Color,
    pub interface: Color,
    pub r#enum: Color,
    pub type_prameter: Color,

    pub function: Color,
    pub method: Color,

    pub variable: Color,
    pub parameter: Color,
    pub property: Color,
    pub enum_member: Color,
    pub event: Color,
}

impl Config {
    pub fn new() -> anyhow::Result<Self> {
        let mut file = std::fs::File::open("config.toml")?;
        let mut buf = "".to_string();
        file.read_to_string(&mut buf)?;
        Ok(toml::from_str(&buf)?)
    }
}
