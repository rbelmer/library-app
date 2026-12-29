use mysql::Pool;
pub mod data;
pub mod error;
pub mod env;

use data::{get_member_by_id,list_members};

type DefaultResult<T> =  std::result::Result<T,Box<dyn std::error::Error>>;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
#[allow(dead_code)]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

pub fn connect() -> DefaultResult<Pool> {
    let opts = env::from_file(env::DEFAULT_ENVIRONNEMENT,".env")?;
    let pool = mysql::Pool::new(opts)?;
    // let conn = pool.get_conn()?;
    return Ok(pool);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() -> DefaultResult<()>{
    let pool = connect()?;
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(pool)
        .invoke_handler(tauri::generate_handler![get_member_by_id])
        .invoke_handler(tauri::generate_handler![list_members])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
    return Ok(());
}