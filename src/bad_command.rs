// Cargo check timings:
// 12 params, all String: 0.22s
// 9 params, all Option<bool>: 6.4s
// 9 params, all Option<string>: 25.5s
#[poise::command(slash_command, prefix_command)]
pub async fn test(
    _ctx: poise::Context<'_, (), Box<dyn std::error::Error + Send + Sync>>,
    _param1: Option<String>,
    _param2: Option<String>,
    _param3: Option<String>,
    _param4: Option<String>,
    _param5: Option<String>,
    _param6: Option<String>,
    _param7: Option<String>,
    _param8: Option<String>,
    // Warning: long compile times, may stall out rust extension
    _param9: Option<String>,
    // Warning: extremely long compile times, may stall out rust extension
    _param10: Option<String>,
    // Warning: doesn't compile on my machine, as it runs out of memory (20+ GB RAM usage).
    // _param11: Option<String>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    Ok(())
}
