use bech32::{Bech32m, Hrp};
use chia::protocol::Bytes32;

pub fn encode_address(puzzle_hash: Bytes32) -> String {
    let hrp = Hrp::parse("xch").expect("valid hrp");
    bech32::encode::<Bech32m>(hrp, &puzzle_hash).expect("Could not encode puzzle hash to bech32m")
}

pub fn compute_col_width(indices: &[u32]) -> usize {
    let last = indices.last().copied().unwrap_or(1000);
    (last.checked_ilog10().unwrap_or(0) + 1).max(3) as usize
}

macro_rules! ROW_FMT {
    () => {
        "{:<col_1_width$} {:<11} {:<63} {:<97}"
    };
}

pub(crate) use ROW_FMT;

mod wallet;

pub use wallet::print_wallet;
