//! `larp warm`: the host pipelines the lists of earlier runs name, made
//! with no title running (`larp_gpu::pipeline::warm`). A start of the title
//! queues the same list and holds the title at its menu until the workers
//! have made it; after this, that start finds every blob on disk.
//!
//! The caches are opened as `run` opens them, and our replacement shaders
//! too: a pipeline's blob is named by its translated code.

use std::io::Write;
use std::time::Instant;

use anyhow::{Context, Result};

pub fn run() -> Result<()> {
    let cfg = larp_core::Config::load()?;
    larp_hle::modules::d3d12x::use_shader_cache(cfg.cache_subdir("shaders")?);
    larp_hle::modules::d3d12x::shader_replace::open().map_err(anyhow::Error::msg)?;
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
