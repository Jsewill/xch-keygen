use rand::seq::index;
use rand_chacha::ChaCha20Rng;

use crate::cli::Args;

pub fn generate_indices(args: &Args, rng: &mut ChaCha20Rng) -> Result<Vec<u32>, String> {
    let offset = args.offset.unwrap_or(0);
    let count = args.addresses.unwrap_or(10);
    let step = u64::from(args.skip.unwrap_or(0)) + 1;

    // Check the last requested index, since the exclusive end can exceed u32::MAX.
    let last = u64::from(offset) + u64::from(count.saturating_sub(1)) * step;
    if last > u64::from(u32::MAX) {
        return Err(format!(
            "Address index {last} exceeds the maximum of {}.",
            u32::MAX
        ));
    }

    let range = args.height.unwrap_or(0).saturating_sub(offset);
    if args.random && range > count {
        let mut indices: Vec<u32> = index::sample(rng, range as usize, count as usize)
            .into_iter()
            .map(|i| offset + i as u32)
            .collect();
        indices.sort_unstable();
        return Ok(indices);
    }

    Ok((0..count)
        .map(|i| offset + (u64::from(i) * step) as u32)
        .collect())
}
