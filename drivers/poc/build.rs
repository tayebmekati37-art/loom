fn main() -> Result<(), wdk_build::ConfigError> {
    wdk_build::Config::from_env_auto()?
        .kmdf("1.33")
        .umdf(None)
        .config()
}

