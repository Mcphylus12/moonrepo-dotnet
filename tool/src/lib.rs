use std::collections::HashMap;

use extism_pdk::*;
use proto_pdk::*;

#[plugin_fn]
pub fn register_tool(_: ()) -> FnResult<Json<RegisterToolOutput>> {
    Ok(Json(RegisterToolOutput {
        name: "dotnet".into(),
        type_of: PluginType::Language,
        minimum_proto_version: Some(Version::new(0, 42, 0)),
        plugin_version: Version::parse(env!("CARGO_PKG_VERSION")).ok(),
        ..RegisterToolOutput::default()
    }))
}

use serde::Deserialize;

#[derive(Deserialize)]
struct ReleasesIndex {
    #[serde(alias = "releases-index")]
    releases_index: Vec<Channel>,
}

#[derive(Deserialize)]
struct Channel {
    #[serde(rename = "latest-sdk")]
    latest_sdk: String
}

#[plugin_fn]
pub fn load_versions(Json(_): Json<LoadVersionsInput>) -> FnResult<Json<LoadVersionsOutput>> {
    // 1. Fetch all channels
    let index: ReleasesIndex = fetch_json(
        "https://dotnetcli.blob.core.windows.net/dotnet/release-metadata/releases-index.json",
    )?;

    let mut versions = vec![];
    for channel in index.releases_index {
        versions.push(channel.latest_sdk);
    }

    

    return Ok(Json(LoadVersionsOutput::from(versions)?));
}

#[plugin_fn]
pub fn resolve_version(
    Json(input): Json<ResolveVersionInput>,
) -> FnResult<Json<ResolveVersionOutput>> {
    let mut output = ResolveVersionOutput::default();

    output.version = Some(input.initial.to_resolved_spec());

    Ok(Json(output))
}


#[plugin_fn]
pub fn download_prebuilt(Json(input): Json<DownloadPrebuiltInput>) -> FnResult<Json<DownloadPrebuiltOutput>> {
     let env = get_host_environment()?;

    check_supported_os_and_arch(
        "dotnet",
        &env,
        permutations! [
            HostOS::Windows => [HostArch::X64],
        ],
    )?;

    let version = input.context.version;
    let arch = env.arch;
    let os = env.os;

    let translated_os = match os {
        HostOS::Windows => "win",
        _ => &format!("{os}")
    };

    let filename = format!("dotnet-sdk-{version}-{translated_os}-{arch}.zip");

    Ok(Json(DownloadPrebuiltOutput {
        download_url: format!("https://builds.dotnet.microsoft.com/dotnet/Sdk/{version}/{filename}"),
        download_name: Some(filename),
        ..DownloadPrebuiltOutput::default()
    }))
}

#[plugin_fn]
pub fn locate_executables(
    Json(_): Json<LocateExecutablesInput>,
) -> FnResult<Json<LocateExecutablesOutput>> {
    let env = get_host_environment()?;

    Ok(Json(LocateExecutablesOutput {
        exes: HashMap::from_iter([
            // Primary
            (
                "dotnet".into(),
                ExecutableConfig::new_primary(
                    env.os.for_native("dotnet", "dotnet.exe")
                )
            )
        ]),
        ..LocateExecutablesOutput::default()
    }))
}