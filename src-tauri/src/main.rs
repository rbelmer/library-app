// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use app_rust_lib::{connect, data::{Member, list_members}};

type Result<T> =  std::result::Result<T,Box<dyn std::error::Error>>;

fn main() -> Result<()>{
    let pool = connect()?;
    let mut conn = pool.get_conn()?;
    println!("{:#?}",Member::list(&mut conn)?);
    app_rust_lib::run()?;
    return Ok(());
}
