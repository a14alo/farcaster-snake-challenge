// SpacetimeDB imports
use spacetimedb::{table, reducer, ReducerContext, Table, Timestamp};

// --- Table Definition ---

#[table(name = snake_score, public)]
#[derive(Clone)]
pub struct SnakeScore {
    #[primary_key]
    wallet_address: String,
    username: String,
    score: i32,
    timestamp: Timestamp,
}

// --- Reducers ---

#[reducer]
pub fn save_score(
    ctx: &ReducerContext,
    wallet_address: String,
    username: String,
    score: i32,
) -> Result<(), String> {
    if let Some(mut existing) = ctx.db.snake_score().wallet_address().find(&wallet_address) {
        if score > existing.score {
            existing.username = username;
            existing.score = score;
            existing.timestamp = ctx.timestamp;
            ctx.db.snake_score().wallet_address().update(existing);
        } else {
            spacetimedb::log::debug!(
                "Ignored lower or equal score {} for wallet {} (current: {})",
                score,
                wallet_address,
                existing.score
            );
        }
    } else {
        let row = SnakeScore {
            wallet_address,
            username,
            score,
            timestamp: ctx.timestamp,
        };
        if let Err(e) = ctx.db.snake_score().try_insert(row) {
            let msg = format!("Failed to insert score: {}", e);
            spacetimedb::log::error!("{}", msg);
            return Err(msg);
        }
    }
    Ok(())
}

#[reducer]
pub fn get_leaderboard(_ctx: &ReducerContext) {
    // No-op: clients should subscribe to the public snake_score table and sort client-side.
}