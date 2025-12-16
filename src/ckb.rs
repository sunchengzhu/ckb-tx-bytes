use serde::{de::DeserializeOwned, Deserialize, Serialize};

use ckb_jsonrpc_types::TransactionWithStatusResponse;
use ckb_types::H256;

#[derive(Debug)]
pub struct RpcError(pub String);

pub struct CkbRpcClient {
    url: String,
    client: reqwest::blocking::Client,
}

#[derive(Serialize)]
struct JsonRpcReq<T> {
    jsonrpc: &'static str,
    id: u64,
    method: &'static str,
    params: T,
}

#[derive(Deserialize)]
struct JsonRpcErrObj {
    code: i64,
    message: String,
}

#[derive(Deserialize)]
struct JsonRpcResp<T> {
    result: Option<T>,
    error: Option<JsonRpcErrObj>,
}

impl CkbRpcClient {
    pub fn new(url: &str) -> Self {
        Self {
            url: url.to_string(),
            client: reqwest::blocking::Client::new(),
        }
    }

    fn post<P: Serialize, R: DeserializeOwned>(
        &self,
        method: &'static str,
        params: P,
    ) -> Result<R, RpcError> {
        let req = JsonRpcReq {
            jsonrpc: "2.0",
            id: 1,
            method,
            params,
        };

        let resp = self
            .client
            .post(&self.url)
            .json(&req)
            .send()
            .map_err(|e| RpcError(format!("http send error: {e}")))?;

        let body: JsonRpcResp<R> = resp
            .json()
            .map_err(|e| RpcError(format!("decode json error: {e}")))?;

        if let Some(err) = body.error {
            return Err(RpcError(format!("RPC error {}: {}", err.code, err.message)));
        }

        body.result
            .ok_or_else(|| RpcError("missing result".to_string()))
    }

    pub fn get_packed_transaction(
        &self,
        hash: H256,
    ) -> Result<TransactionWithStatusResponse, RpcError> {
        self.post("get_transaction", (hash, Some("0x0")))
    }
}
