// SPDX-License-Identifier: ITS-1.1
pragma solidity ^0.8.20;

import "@openzeppelin/contracts/security/ReentrancyGuard.sol";

/**
 * @title ITSBountyEngine
 * @notice Manages the Distributed Vulnerability Economy.
 *         Every registered dependency contributes micro-fees to a security pool.
 *         Verified Zero-Days are paid out from this pool.
 */
contract ITSBountyEngine is ReentrancyGuard {

    struct Library {
        bytes32 libHash;          // Hash of the dependency
        uint256 securityPool;     // Total amount pooled for this library
        uint256 contributorCount; // Number of entities funding this pool
        bool isVerified;          // Is the library verified by the community?
    }

    mapping(bytes32 => Library) public libraries;
    
    // Tracks if an entity (corporation/company) has opted out
    mapping(bytes32 => mapping(address => bool)) public isFreeRider;
    
    // Tracks micro-contributions
    mapping(bytes32 => mapping(address => uint256)) public contributions;

    address public tgoGovernance;
    
    event Contributed(bytes32 indexed libHash, address indexed entity, uint256 amount);
    event OptedOut(bytes32 indexed libHash, address indexed entity);
    event BountyPaid(bytes32 indexed libHash, address indexed hacker, uint256 amount);

    modifier onlyTGO() {
        require(msg.sender == tgoGovernance, "Only TGO can trigger payout");
        _;
    }

    // A company registers its dependency and pays the micro-fee
    function contributeToDependency(bytes32 libHash) external payable {
        require(!isFreeRider[libHash][msg.sender], "You are flagged as a free-rider");
        require(msg.value > 0, "Contribution must be greater than 0");

        libraries[libHash].securityPool += msg.value;
        libraries[libHash].contributorCount += 1;
        contributions[libHash][msg.sender] += msg.value;

        emit Contributed(libHash, msg.sender, msg.value);
    }

    // A company chooses to opt out (this gets logged publicly on-chain)
    function optOut(bytes32 libHash) external {
        isFreeRider[libHash][msg.sender] = true;
        emit OptedOut(libHash, msg.sender);
    }

    // TGO pays the ethical hacker after verifying the Zero-Day
    function payBounty(bytes32 libHash, address payable hacker) external onlyTGO nonReentrant {
        uint256 amount = libraries[libHash].securityPool;
        require(amount > 0, "No bounty available");

        libraries[libHash].securityPool = 0; // Reset pool
        (bool success, ) = hacker.call{value: amount}("");
        require(success, "Transfer failed");

        emit BountyPaid(libHash, hacker, amount);
    }
}
