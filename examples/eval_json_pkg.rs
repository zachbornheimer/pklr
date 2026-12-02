use std::process::ExitCode;
fn main() -> ExitCode {
    let Some(path) = std::env::args_os().nth(1) else {
        return ExitCode::from(2);
    };
    let cache = std::path::PathBuf::from("/tmp/hk-install/r3/pkgcache");
    let zip = std::fs::read(
        std::path::PathBuf::from(std::env::var_os("HOME").unwrap())
            .join("Library/Caches/pklr/packages/550076141cfd8963.zip"),
    )
    .unwrap();
    match pklr::EvaluatorBuilder::new()
        .package_cache_dir(cache)
        .offline(true)
        .preload_package(
            "https://github.com/jdx/hk/releases/download/v2.5.0/hk@2.5.0.zip",
            "zip",
            zip,
        )
        .eval_to_json(std::path::Path::new(&path))
    {
        Ok(json) => {
            println!("{}", serde_json::to_string_pretty(&json).unwrap());
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}
