use library_app::{data, env};

type Result<T> =  std::result::Result<T,Box<dyn std::error::Error>>;


fn connect() -> Result<mysql::PooledConn> {
    let opts = env::from_file(env::DEFAULT_ENVIRONNEMENT,".env")?;
    let pool = mysql::Pool::new(opts)?;
    let conn = pool.get_conn()?;
    return Ok(conn);
}

fn main() -> Result<()> {
    let conn = connect()?;
    let member = data::Member::from_id(1, conn)?;
    println!("{:#?}",member);
    return Ok(());
}
