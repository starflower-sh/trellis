use postgresql_embedded::{PostgreSQL, Result};
use sqlx::{Pool, Postgres};

pub async fn graceful_shutdown(mut postgresql: Option<PostgreSQL>, main_pool: Pool<Postgres>) -> Result<()> {
    println!("Gracefully shutting down postgres server");

    main_pool.close().await;

    if let Some(postgresql) = postgresql.as_mut() {
        postgresql.stop().await?;
    }
    Ok(())
}
