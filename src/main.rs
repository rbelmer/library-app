use library_app::{data::Member, env};

type Result<T> =  std::result::Result<T,Box<dyn std::error::Error>>;


fn connect() -> Result<mysql::PooledConn> {
    let opts = env::from_file(env::DEFAULT_ENVIRONNEMENT,".env")?;
    let pool = mysql::Pool::new(opts)?;
    let conn = pool.get_conn()?;
    return Ok(conn);
}

fn main() -> Result<()> {
    let mut conn = connect()?;
    let m = Member::from_id(5, &mut conn)?;
    println!("{:#?}",m);
    // Loan::new(1, 1, None).register(&mut conn)?;
    return Ok(());
}

