// SPDX-License-Identifier: LicenseRef-ITS-Draft
// Status: Unreleased Draft (baseline ITS v1.5.0)
pragma solidity ^0.8.24;

/// @title ITS Stable Accounting Unit Ledger
/// @notice Unit of account backed by a segregated reserve basket.
///         No AMM, no speculation, no governance weight.
contract ITSSauLedger {
    address public tgoGovernance;
    mapping(address => bool) public registeredWallets;
    mapping(address => uint256) public balanceOf;
    uint256 public totalReserve;

    event WalletRegistered(address indexed wallet, bool status);
    event ReserveDeposited(address indexed from, uint256 amount, bytes32 proof);
    event PayoutExecuted(bytes32 indexed sealId, address indexed to, uint256 amount, bytes32 usageProof);

    modifier onlyRegistered(address a) {
        require(registeredWallets[a], "NOT_REGISTERED_WALLET");
        _;
    }

    constructor(address _tgoGovernance) {
        tgoGovernance = _tgoGovernance;
    }

    function setRegisteredWallet(address wallet, bool status) external {
        require(msg.sender == tgoGovernance, "ONLY_TGO");
        registeredWallets[wallet] = status;
        emit WalletRegistered(wallet, status);
    }

    function depositReserve(uint256 amount, bytes32 proof) external {
        totalReserve += amount;
        balanceOf[msg.sender] += amount;
        emit ReserveDeposited(msg.sender, amount, proof);
    }

    function transferRegistered(address to, uint256 amount)
        external
        onlyRegistered(msg.sender)
        onlyRegistered(to)
    {
        require(balanceOf[msg.sender] >= amount, "INSUFFICIENT_SAU");
        balanceOf[msg.sender] -= amount;
        balanceOf[to] += amount;
    }

    function payoutFromEscrow(bytes32 sealId, address to, uint256 amount, bytes32 usageProof)
        external
    {
        require(msg.sender == tgoGovernance, "ONLY_TGO");
        require(totalReserve >= amount, "INSUFFICIENT_RESERVE");
        require(registeredWallets[to], "NOT_REGISTERED_WALLET");
        totalReserve -= amount;
        balanceOf[to] += amount;
        emit PayoutExecuted(sealId, to, amount, usageProof);
    }
}
