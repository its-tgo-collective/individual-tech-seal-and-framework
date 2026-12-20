// SPDX-License-Identifier: LicenseRef-ITS-Draft
// Status: Unreleased Draft (baseline ITS v1.5.0)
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

    mapping(bytes32 => Quote) public quotes;

    event QuoteIssued(bytes32 indexed quoteId, bytes32 indexed sealId, address indexed operator, uint256 sauAmount);
    event EscrowFunded(bytes32 indexed quoteId, uint256 amount);
    event QuoteSettled(bytes32 indexed quoteId, uint256 usedSau, bytes32 usageProof);

    function issueQuote(
        bytes32 quoteId,
        bytes32 sealId,
        address operator,
        uint256 quotedSau,
        uint256 trueUpCapBps,
        uint256 validitySeconds
    ) external {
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
        require(!q.settled && !q.refunded, "INACTIVE");
        require(block.timestamp <= q.expiry, "QUOTE_EXPIRED");
        q.escrowSau += msg.value;
        emit EscrowFunded(quoteId, msg.value);
    }

    function settleQuote(bytes32 quoteId, uint256 actualSau, bytes32 usageProof) external {
        Quote storage q = quotes[quoteId];
        require(!q.settled && !q.refunded, "INACTIVE");
        uint256 cap = (q.quotedSau * (10000 + q.trueUpCapBps)) / 10000;
        require(actualSau <= cap, "TRUE_UP_CAP_EXCEEDED");
        require(q.escrowSau >= actualSau, "ESCROW_INSUFFICIENT");
        q.settled = true;
        emit QuoteSettled(quoteId, actualSau, usageProof);
    }
}
