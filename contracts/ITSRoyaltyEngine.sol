// SPDX-License-Identifier: LicenseRef-ITS-Public-License-1.2.0
// Status: Released (ITS v1.6.0)
pragma solidity ^0.8.24;

interface IITSSauLedger {
    function payoutFromEscrow(bytes32 sealId, address to, uint256 amount, bytes32 usageProof) external;
}

/// @title ITS Royalty & Split Engine
/// @notice Settles attested usage events into SAU payouts via ITSSauLedger.
contract ITSRoyaltyEngine {
    struct Split {
        address originalCreator;
        address contributorsDistributor;
        address treasury;
        uint16 creatorBps;
        uint16 contributorsBps;
        uint16 treasuryBps;
    }

    address public tgoGovernance;
    mapping(address => bool) public authorizedAttestors;
    mapping(bytes32 => Split) public splits;
    IITSSauLedger public sauLedger;

    event GovernanceTransferred(address indexed from, address indexed to);
    event AttestorSet(address indexed attestor, bool status);
    event SplitConfigured(bytes32 indexed sealId, address indexed originalCreator);
    event UsageSettled(
        bytes32 indexed sealId,
        address indexed operator,
        uint256 tokenCount,
        uint256 sauAmount,
        bytes32 usageProof
    );

    modifier onlyGovernance() {
        require(msg.sender == tgoGovernance, "ONLY_TGO_GOVERNANCE");
        _;
    }

    modifier onlyAttestor() {
        require(msg.sender == tgoGovernance || authorizedAttestors[msg.sender], "NOT_AUTHORIZED_ATTESTOR");
        _;
    }

    constructor(address governance, IITSSauLedger ledger) {
        require(governance != address(0), "ZERO_GOVERNANCE");
        require(address(ledger) != address(0), "ZERO_LEDGER");
        tgoGovernance = governance;
        sauLedger = ledger;
    }

    function transferGovernance(address newGovernance) external onlyGovernance {
        require(newGovernance != address(0), "ZERO_GOVERNANCE");
        emit GovernanceTransferred(tgoGovernance, newGovernance);
        tgoGovernance = newGovernance;
    }

    function setAttestor(address attestor, bool status) external onlyGovernance {
        authorizedAttestors[attestor] = status;
        emit AttestorSet(attestor, status);
    }

    function setSplit(
        bytes32 sealId,
        address originalCreator,
        address contributorsDistributor,
        address treasury,
        uint16 creatorBps,
        uint16 contributorsBps,
        uint16 treasuryBps
    ) external onlyGovernance {
        require(
            creatorBps + contributorsBps + treasuryBps == 10000,
            "INVALID_BPS"
        );
        splits[sealId] = Split({
            originalCreator: originalCreator,
            contributorsDistributor: contributorsDistributor,
            treasury: treasury,
            creatorBps: creatorBps,
            contributorsBps: contributorsBps,
            treasuryBps: treasuryBps
        });
        emit SplitConfigured(sealId, originalCreator);
    }

    function settleUsage(
        bytes32 sealId,
        address operator,
        uint256 tokenCount,
        uint256 oracleRateSauPerToken,
        bytes32 usageProof
    ) external onlyAttestor {
        Split memory s = splits[sealId];
        require(s.originalCreator != address(0), "NO_SPLIT");

        uint256 totalSau = tokenCount * oracleRateSauPerToken;
        uint256 creatorAmt = (totalSau * s.creatorBps) / 10000;
        uint256 contribAmt = (totalSau * s.contributorsBps) / 10000;
        uint256 treasuryAmt = totalSau - creatorAmt - contribAmt;

        sauLedger.payoutFromEscrow(sealId, s.originalCreator, creatorAmt, usageProof);
        sauLedger.payoutFromEscrow(sealId, s.contributorsDistributor, contribAmt, usageProof);
        sauLedger.payoutFromEscrow(sealId, s.treasury, treasuryAmt, usageProof);

        emit UsageSettled(sealId, operator, tokenCount, totalSau, usageProof);
    }
}
