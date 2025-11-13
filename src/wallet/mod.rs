use std::env;

use anyhow::{Context, Result};
use ethers::signers::{LocalWallet, Signer};
use ethers::types::Address;

#[derive(Clone, Debug)]
pub struct Wallet {
    inner: LocalWallet,
}

impl Wallet {
    pub fn from_private_key(private_key: &str) -> Result<Self> {
        let wallet: LocalWallet = private_key
            .parse()
            .context("Failed to parse private key into wallet")?;
        Ok(Self { inner: wallet })
    }

    pub fn from_env() -> Result<Self> {
        let private_key =
            env::var("PRIVATE_KEY").context("PRIVATE_KEY environment variable not set")?;
        Self::from_private_key(&private_key)
    }

    pub fn address(&self) -> Address {
        self.inner.address()
    }

    pub fn signer(&self) -> &LocalWallet {
        &self.inner
    }
}
