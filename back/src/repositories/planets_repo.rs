use crate::db::planet::PlanetRow;
use anyhow::Result;
use sqlx::SqlitePool;

pub async fn fetch_player_by_id(pool: &SqlitePool, player_id: i64) -> Result<PlanetRow> {
    let player = sqlx::query_as::<_, PlanetRow>("SELECT * FROM players WHERE id = ?")
        .bind(player_id)
        .fetch_one(pool)
        .await
        .inspect_err(|e| tracing::error!("Database error in fetch_player_by_id: {:?}", e))?;
    Ok(player)
}

pub async fn fetch_planet_by_id(pool: &SqlitePool, planet_id: i64) -> Result<PlanetRow> {
    let planet = sqlx::query_as::<_, PlanetRow>("SELECT * FROM planets WHERE id = ?")
        .bind(planet_id)
        .fetch_one(pool)
        .await
        .inspect_err(|e| tracing::error!("Database error in fetch_planet_by_id: {:?}", e))?;

    Ok(planet)
}
