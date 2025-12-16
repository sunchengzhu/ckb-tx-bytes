mod ckb;

use crate::ckb::CkbRpcClient;
use ckb_jsonrpc_types::Either;
use ckb_types::{h256, H256};

const TEST_CKB_RPC_URL: &str = "https://testnet.ckbapp.dev";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ckb_client = CkbRpcClient::new(TEST_CKB_RPC_URL);

    let hash: H256 = h256!("0x75286311d4676bce54b3e22930c6cb03e32398d82562ed1599ba6b9d7eaece62");

    let resp = ckb_client
        .get_packed_transaction(hash)
        .map_err(|e| e.0)?;

    let tx = resp.transaction.ok_or("transaction not found")?;

    let raw = match tx.inner {
        Either::Right(b) => b, // packed tx bytes
        Either::Left(_) => unreachable!("verbosity=0 must return packed tx bytes"),
    };

    let bytes = raw.as_bytes();
    let total_size = u32::from_le_bytes(bytes[0..4].try_into().unwrap()) as usize;

    println!("molecule.total_size: {} bytes", total_size);
    println!("packed_bytes.len: {} bytes", bytes.len());

    Ok(())
}
