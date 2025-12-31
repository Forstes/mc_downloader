use anyhow::Result;
use clap::Parser;
use mc_downloader::bundle;
use rayon::ThreadPoolBuilder;

#[derive(Parser)]
pub struct Args {
    #[arg(long)]
    pub mc_version: String,

    #[arg(long, value_enum, default_value = "vanilla")]
    pub loader: bundle::Loader,

    #[arg(long, value_parser = ["linux", "windows", "osx"], default_value = "linux")]
    pub os: String,

    #[arg(long, value_parser = ["x86_64", "x86_32"], default_value = "x86_64")]
    pub arch: String,
}

fn main() -> Result<()> {
    ThreadPoolBuilder::new().num_threads(8).build_global().unwrap();

    let args = Args::parse();

    bundle::build_bundle(
        &args.mc_version,
        bundle::Loader::Fabric,
        bundle::Target {
            os: args.os,
            arch: args.arch,
        },
        "./mc-bundle",
    )
}
