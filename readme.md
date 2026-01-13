# About
This project is a minimum reproducible example of a bug I have encountered regarding Option<T> causing the poise::command proc-macro to increase in compilation time exponentially

# The bug
Given a command like the following with many `Option<T>` parameters, the `poise::command` proc-macro leads to exponentially increasing compilation times for commands with more parameters. This affect does not occur for non-optional parameters.
```rs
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
    // _param10: Option<String>,
    // Warning: doesn't compile on my machine, as it runs out of memory (20+ GB RAM usage).
    // _param11: Option<String>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    Ok(())
}
```

Below are some data from my testing

| Case | `cargo check` time |
|------|--------|
| 12 `String` params | 0.22s |
| 8 `Option<bool>` params | 0.22s |
| 9 `Option<bool>` params | 6.4s |
| 10 `Option<bool>` params | 27.51s |
| 8 `Option<String>` params | 0.22s |
| 9 `Option<String>` params | 25.5s |
| 10 `Option<String>` params | 2m 57s |
