// SPDX-License-Identifier: LicenseRef-ITS-Public-License-1.2.0
// Status: Released (ITS v1.6.0)
// NOTE: Escrow is handled in native currency (msg.value). For SAU/ERC-20 escrow,
// replace fundEscrow with an ERC-20 transferFrom implementation.
pragma solidity ^0.8.24;

/// @title Pre-Usage Quote & Escrow Engine
/// @notice Binding quote before decryption, training, or inference.
contract ITSQuoteEngine {
    struct Quote {
        bytes32 sealId;
        address operator;
        uint256 quotedSau;
        uint256 escrowSau;
        uint256 trueUpCapBps; // e.g. 2000 = +20%
        uint256 expiry;
        bool settled;
        bool refunded;
    }

    address public tgoGovernance;
    mapping(address => bool) public authorizedIssuers;
    mapping(address => bool) public authorizedSettlers;
    mapping(bytes32 => Quote) public quotes;

    event GovernanceTransferred(address indexed from, address indexed to);
    event IssuerSet(address indexed issuer, bool status);
    event SettlerSet(address indexed settler, bool status);
    event QuoteIssued(bytes32 indexed quoteId, bytes32 indexed sealId, address indexed operator, uint256 sauAmount);
    event EscrowFunded(bytes32 indexed quoteId, uint256 amount);
    event QuoteSettled(bytes32 indexed quoteId, uint256 usedSau, bytes32 usageProof);

    modifier onlyGovernance() {
        require(msg.sender == tgoGovernance, "ONLY_TGO_GOVERNANCE");
        _;
    }

    modifier onlyIssuer() {
        require(msg.sender == tgoGovernance || authorizedIssuers[msg.sender], "NOT_AUTHORIZED_ISSUER");
        _;
    }

    modifier onlySettler() {
        require(msg.sender == tgoGovernance || authorizedSettlers[msg.sender], "NOT_AUTHORIZED_SETTLER");
        _;
    }

    constructor(address governance) {
        require(governance != address(0), "ZERO_GOVERNANCE");
        tgoGovernance = governance;
    }

    function transferGovernance(address newGovernance) external onlyGovernance {
        require(newGovernance != address(0), "ZERO_GOVERNANCE");
        emit GovernanceTransferred(tgoGovernance, newGovernance);
        tgoGovernance = newGovernance;
    }

    function setIssuer(address issuer, bool status) external onlyGovernance {
        authorizedIssuers[issuer] = status;
        emit IssuerSet(issuer, status);
    }

    function setSettler(address settler, bool status) external onlyGovernance {
        authorizedSettlers[settler] = status;
        emit SettlerSet(settler, status);
    }

    function issueQuote(
        bytes32 quoteId,
        bytes32 sealId,
        address operator,
        uint256 quotedSau,
        uint256 trueUpCapBps,
        uint256 validitySeconds
    ) external onlyIssuer {
        require(quotes[quoteId].expiry == 0, "QUOTE_EXISTS");
        quotes[quoteId] = Quote({
            sealId: sealId,
            operator: operator,
            quotedSau: quotedSau,
            escrowSau: 0,
            trueUpCapBps: trueUpCapBps,
            expiry: block.timestamp + validitySeconds,
            settled: false,
            refunded: false
        });
        emit QuoteIssued(quoteId, sealId, operator, quotedSau);
    }

    function fundEscrow(bytes32 quoteId) external payable {
        Quote storage q = quotes[quoteId];
        require(msg.sender == q.operator, "NOT_QUOTE_OPERATOR");
        require(!q.settled && !q.refunded, "INACTIVE");
        require(block.timestamp <= q.expiry, "QUOTE_EXPIRED");
        q.escrowSau += msg.value;
        emit EscrowFunded(quoteId, msg.value);
    }

    function settleQuote(bytes32 quoteId, uint256 actualSau, bytes32 usageProof)
        external
        onlySettler
    {
        Quote storage q = quotes[quoteId];
        require(!q.settled && !q.refunded, "INACTIVE");
        uint256 cap = (q.quotedSau * (10000 + q.trueUpCapBps)) / 10000;
        require(actualSau <= cap, "TRUE_UP_CAP_EXCEEDED");
        require(q.escrowSau >= actualSau, "ESCROW_INSUFFICIENT");
        q.settled = true;
        emit QuoteSettled(quoteId, actualSau, usageProof);
    }
}
