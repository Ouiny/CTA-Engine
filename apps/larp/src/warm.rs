//! `larp warm`: the host pipelines the lists of earlier runs name, made
//! with no title running (`larp_gpu::pipeline::warm`). A start of the title
//! queues the same list and holds the title at its menu until the workers
//! have made it; after this, that start finds every blob on disk.
//!
//! The caches are opened as `run` opens them: the shader cache, the
//! pipelines' folder (`LARP_PIPELINE_CACHE_DIR`, else `pipeline_cache_dir`
//! in the settings file of the title in `LARP_GAME_DIR`, else the cache's),
//! and our replacement shaders, since a pipeline's blob is named by its
//! translated code.
//!
//! `larp warm --check` makes none: it counts those a warm-up would make
//! (`larp_gpu::pipeline::check_warm`), for a launcher to ask whether to warm
//! up before the title starts.

use std::io::Write;
use std::time::Instant;

use anyhow::{Context, Result};

pub fn run() -> Result<()> {
    open_caches()?;
    let began = Instant::now();
    let mut last = (u64::MAX, u64::MAX);
    let (made, of) = larp_hle::modules::d3d12x::warm_pipelines(|made, of| {
        if (made, of) != last {
            last = (made, of);
            println!("warm {made} / {of}");
            let _ = std::io::stdout().flush();
        }
    })
    .context("no host D3D12 device")?;
    println!("warm done {made} / {of} in {} s", began.elapsed().as_secs());
    Ok(())
}

/// `larp warm --check`: prints `warm check <missing> / <of>`, of the listed
/// pipelines the ones a warm-up would make and the ones it would queue
/// (`0 / 0` with no list, a first run).
pub fn check() -> Result<()> {
    open_caches()?;
    let (missing, of) = larp_hle::modules::d3d12x::check_warm_pipelines().context("no host D3D12 device")?;
    println!("warm check {missing} / {of}");
    Ok(())
}

/// The shader cache, the pipelines' folder, and our replacement shaders, as
/// `run` opens them (`crate::run::pipelines_dir`).
fn open_caches() -> Result<()> {
    let cfg = larp_core::Config::load()?;
    // Without a game folder no title is known, and no settings file is read.
    let settings = cfg.game_dir.as_deref().map(|dir| crate::run::title_in(&cfg, dir).1).unwrap_or_default();
    let pipelines = crate::run::pipelines_dir(&cfg, &settings)?;
    larp_hle::modules::d3d12x::use_shader_cache(cfg.cache_subdir("shaders")?, pipelines);
    larp_hle::modules::d3d12x::shader_replace::open().map_err(anyhow::Error::msg)
}
