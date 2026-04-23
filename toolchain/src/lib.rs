use extism_pdk::*;
use moon_pdk_api::*;
pub use example_plugin::*;

#[plugin_fn]
pub fn register_toolchain(
    Json(_): Json<RegisterToolchainInput>,
) -> FnResult<Json<RegisterToolchainOutput>> {

    Ok(Json(RegisterToolchainOutput {
        name: "dotnet".into(),
        plugin_version: env!("CARGO_PKG_VERSION").into(),
        ..Default::default()
    }))
}