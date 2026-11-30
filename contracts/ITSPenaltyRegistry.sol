// SPDX-License-Identifier: ITS-1.1
pragma solidity ^0.8.20;

contract ITSPenaltyRegistry {
    enum ViolationType { Z2_INTRUSION, Z3_AUDIT_ABUSE, Z6_LICENSE_BREACH }
    struct Violation {
        bytes32 projectId;
        address offender;
        ViolationType vType;
        bytes32 proofHash;
        uint256 penaltyAmount;
        uint256 timestamp;
        bool resolved;
    }
    Violation[] public violations;
    mapping(address => bool) public tgoSigners;
    event ViolationRecorded(uint256 indexed id, bytes32 projectId, address offender, ViolationType vType);
    event PenaltyApplied(uint256 indexed id, uint256 amount);

    function recordViolation(bytes32 projectId, address offender, ViolationType vType, bytes32 proofHash, uint256 penaltyAmount) external {
        require(tgoSigners[msg.sender], "Only TGO signers");
        violations.push(Violation(projectId, offender, vType, proofHash, penaltyAmount, block.timestamp, false));
        emit ViolationRecorded(violations.length - 1, projectId, offender, vType);
    }
    function applyPenalty(uint256 violationId) external {
        require(tgoSigners[msg.sender], "Only TGO signers");
        Violation storage v = violations[violationId];
        require(!v.resolved, "Already resolved");
        v.resolved = true;
        emit PenaltyApplied(violationId, v.penaltyAmount);
    }
}
