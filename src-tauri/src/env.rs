use std::{env, fs::read_to_string};
use std::collections::HashMap;
use mysql::OptsBuilder;

type Result<T> =  std::result::Result<T,Box<dyn std::error::Error>>;

/// Environnemnt variable default prefix
/// can be changed by defining the environnment variable at compilation
pub const DEFAULT_ENVIRONNEMENT: &str = match option_env!("DEFAULT_ENVIRONNEMENT") {
    Some(v) => v,
    None => "LIBAPP",
};


pub fn from_env(prefix: &str) -> Result<OptsBuilder> {
    let ip = env::var(format!("{}_{}",prefix,"ADDR"))?;
    let port: u16 = env::var(format!("{}_{}",prefix,"PORT"))?.parse()?;
    let password = env::var(format!("{}_{}",prefix,"PASS"))?;
    let uname = env::var(format!("{}_{}",prefix,"USER"))?;
    let dbname = env::var(format!("{}_{}",prefix,"DB"))?;
    
    Ok(OptsBuilder::new().ip_or_hostname(Some(ip)).tcp_port(port).pass(Some(password)).user(Some(uname)).db_name(Some(dbname)))
}

pub fn from_file(prefix: &str,path: &str) -> Result<OptsBuilder> {
    let file_content = read_to_string(path)?;
    let map:HashMap<String, String> = file_content
    .lines()
    .map(str::trim)
    .filter(|line| !line.starts_with('#'))
    .filter_map(|line| line.split_once('='))
    .map(|(key, value)| {
        let value = value.trim();
        // retire une seule paire de guillemets englobants
        let value = value
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .unwrap_or(value);
        (key.trim().to_string(), value.to_string())
    })
    .collect();
    for (key,value) in map {
        unsafe{env::set_var(key, value)};
    }
    from_env(prefix)
}