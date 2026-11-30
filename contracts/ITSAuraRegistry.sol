// SPDX-License-Identifier: ITS-1.1
pragma solidity ^0.8.20;

contract ITSAuraRegistry {
    struct Aura {
        bytes32 commitment;
        address founder;
        uint256 publishedAt;
    }
    mapping(bytes32 => Aura) public auras;
    event AuraRegistered(bytes32 indexed projectId, address indexed founder);
    event AuraChallenge(bytes32 indexed projectId, bytes32 challengerCommitment);

    function register(bytes32 projectId, bytes32 commitment) external {
        require(auras[projectId].founder == address(0), "Already registered");
        auras[projectId] = Aura({ commitment: commitment, founder: msg.sender, publishedAt: block.timestamp });
        emit AuraRegistered(projectId, msg.sender);
    }

    function challenge(bytes32 projectId, bytes32 challengerCommitment) external {
        require(auras[projectId].commitment != challengerCommitment, "Same aura");
        emit AuraChallenge(projectId, challengerCommitment);
    }
}
