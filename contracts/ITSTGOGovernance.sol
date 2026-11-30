// SPDX-License-Identifier: ITS-1.1
pragma solidity ^0.8.20;

contract ITSTGOGovernance {
    struct Proposal {
        bytes32 actionHash;
        uint256 approvals;
        uint256 createdAt;
        uint256 executedAt;
        bool executed;
    }
    mapping(bytes32 => Proposal) public proposals;
    mapping(address => bool) public signers;
    uint256 public threshold;
    modifier onlySigner() { require(signers[msg.sender], "Not a TGO signer"); _; }

    function propose(bytes32 proposalId, bytes32 actionHash) external onlySigner {
        require(proposals[proposalId].createdAt == 0, "Already proposed");
        proposals[proposalId] = Proposal(actionHash, 1, block.timestamp, 0, false);
    }
    function approve(bytes32 proposalId) external onlySigner {
        Proposal storage p = proposals[proposalId];
        require(!p.executed, "Already executed");
        p.approvals += 1;
    }
    function execute(bytes32 proposalId) external onlySigner {
        Proposal storage p = proposals[proposalId];
        require(!p.executed, "Already executed");
        require(p.approvals >= threshold, "Threshold not reached");
        p.executed = true;
        p.executedAt = block.timestamp;
    }
}
