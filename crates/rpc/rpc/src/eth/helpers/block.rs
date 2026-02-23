//! Contains RPC handler implementations specific to blocks.

use reth_rpc_convert::RpcConvert;
use reth_rpc_eth_api::{
    helpers::{EthBlocks, LoadBlock, LoadPendingBlock},
    FromEvmError, RpcNodeCore,
};
use reth_rpc_eth_types::EthApiError;

use crate::EthApi;

impl<N, Rpc> EthBlocks for EthApi<N, Rpc>
where
    N: RpcNodeCore,
    EthApiError: FromEvmError<N::Evm>,
    Rpc: RpcConvert<Primitives = N::Primitives, Error = EthApiError>,
{
}

impl<N, Rpc> LoadBlock for EthApi<N, Rpc>
where
    Self: LoadPendingBlock,
    N: RpcNodeCore,
    Rpc: RpcConvert<Primitives = N::Primitives, Error = EthApiError>,
{
}

#[cfg(test)]
mod tests {
    use crate::{eth::helpers::types::EthRpcConverter, EthApiBuilder};
    use alloy_consensus::{Block, BlockBody, Header};
    use alloy_eips::BlockId;
    use reth_chainspec::{ChainSpec, ChainSpecProvider};
    use reth_evm_ethereum::EthEvmConfig;
    use reth_network_api::noop::NoopNetwork;
    use reth_primitives_traits::RecoveredBlock;
    use reth_provider::test_utils::MockEthProvider;
    use reth_rpc_eth_api::{helpers::LoadBlock, node::RpcNodeCoreAdapter};
    use reth_rpc_eth_types::builder::config::PendingBlockKind;
    use reth_transaction_pool::test_utils::{testing_pool, TestPool};

    type TestEthApi = crate::EthApi<
        RpcNodeCoreAdapter<MockEthProvider, TestPool, NoopNetwork, EthEvmConfig>,
        EthRpcConverter<ChainSpec>,
    >;

    fn build_eth_api(provider: MockEthProvider, kind: PendingBlockKind) -> TestEthApi {
        EthApiBuilder::new(
            provider.clone(),
            testing_pool(),
            NoopNetwork::default(),
            EthEvmConfig::new(provider.chain_spec()),
        )
        .pending_block_kind(kind)
        .build()
    }

    /// When `--rpc.pending-block=none`, `recovered_block(BlockId::pending())` should return
    /// `None` even if the provider has a CL-delivered pending block. Currently it bypasses the
    /// `pending_block_kind` check and returns the block anyway.
    #[tokio::test]
    async fn pending_block_kind_none_ignores_provider_pending_block() {
        let provider = MockEthProvider::default();

        // Simulate a CL-delivered pending block in the provider.
        let pending = RecoveredBlock::new_unhashed(
            Block {
                header: Header { number: 1, ..Default::default() },
                body: BlockBody::default(),
            },
            vec![],
        );
        provider.set_pending_block(pending);

        let eth_api = build_eth_api(provider, PendingBlockKind::None);

        // With pending_block_kind=None, querying for the pending block should return None.
        let result = LoadBlock::recovered_block(&eth_api, BlockId::pending())
            .await
            .expect("should not error");

        assert!(result.is_none(), "expected None when pending_block_kind is None, but got Some");
    }

    /// When `--rpc.pending-block=none`, `block_transaction_count(BlockId::pending())` should
    /// also return `None`.
    #[tokio::test]
    async fn pending_block_kind_none_ignores_block_transaction_count() {
        use reth_rpc_eth_api::helpers::EthBlocks;

        let provider = MockEthProvider::default();

        let pending = RecoveredBlock::new_unhashed(
            Block {
                header: Header { number: 1, ..Default::default() },
                body: BlockBody::default(),
            },
            vec![],
        );
        provider.set_pending_block(pending);

        let eth_api = build_eth_api(provider, PendingBlockKind::None);

        let result = EthBlocks::block_transaction_count(&eth_api, BlockId::pending())
            .await
            .expect("should not error");

        assert!(result.is_none(), "expected None when pending_block_kind is None, but got Some");
    }
}
