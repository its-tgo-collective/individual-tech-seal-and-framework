// SPDX-License-Identifier: ITS-1.1
pragma solidity ^0.8.20;

import "@openzeppelin/contracts/security/ReentrancyGuard.sol";

/**
 * @title ITSRoyaltyEngine
 * @notice Sells royalty tokens. Belohnt Early Adopters (Zeit > Masse).
 *         Investoren erhalten keine Stimmrechte, nur Rendite.
 *         Keine Empfehlungsprovisionen (Anti-Affiliate).
 */
contract ITSRoyaltyEngine is ReentrancyGuard {

    struct Project {
        address founder;
        bytes32 sealHash;
        uint256 totalRoyaltyBps;   // Gewichtete Summe aller effektiven BPS
        uint256 totalRaised;
        uint256 investorCount;     // Zählt für Early-Phasen
        bool    frozen;
    }

    struct RoyaltyToken {
        address investor;
        uint256 shareBps;
        uint256 effectiveShareBps;
        uint256 investedAt;
        bool    active;
        bool    isPublic;
    }

    mapping(bytes32 => Project)         public projects;
    mapping(bytes32 => RoyaltyToken[])  public tokens;
    mapping(bytes32 => address[])       public publicInvestors; // Hall of Fame
    mapping(address => uint256)         public claimable;

    // Early-Adopter-Phasen (Zeit > Masse)
    uint256 public constant PHASE_1_LIMIT = 100;
    uint256 public constant PHASE_2_LIMIT = 1000;
    uint256 public constant PHASE_1_MULTIPLIER = 200; // 2.0x
    uint256 public constant PHASE_2_MULTIPLIER = 150; // 1.5x

    event Invested(bytes32 indexed projectId, address indexed investor, uint256 amount, bool isPublic);
    event Payout(bytes32 indexed projectId, uint256 totalRevenue);
    event Frozen(bytes32 indexed projectId, bytes32 reasonHash);

    function invest(bytes32 projectId, uint256 shareBps, bool makePublic) external payable nonReentrant {
        Project storage p = projects[projectId];
        require(!p.frozen, "Project frozen (Z6 violation)");

        uint256 multiplier = 100; // Standard 1.0x
        if (p.investorCount < PHASE_1_LIMIT) {
            multiplier = PHASE_1_MULTIPLIER;
        } else if (p.investorCount < PHASE_2_LIMIT) {
            multiplier = PHASE_2_MULTIPLIER;
        }

        uint256 effectiveBps = (shareBps * multiplier) / 100;
        require(p.totalRoyaltyBps + effectiveBps <= 5000, "Total royalty cap (50%) exceeded");

        p.totalRoyaltyBps += effectiveBps;
        p.totalRaised += msg.value;
        p.investorCount += 1;

        tokens[projectId].push(RoyaltyToken({
            investor: msg.sender,
            shareBps: shareBps,
            effectiveShareBps: effectiveBps,
            investedAt: block.timestamp,
            active: true,
            isPublic: makePublic
        }));

        if (makePublic) {
            publicInvestors[projectId].push(msg.sender);
        }

        emit Invested(projectId, msg.sender, msg.value, makePublic);
    }

    function distributeRevenue(bytes32 projectId) external payable nonReentrant {
        Project storage p = projects[projectId];
        require(msg.sender == p.founder, "Only founder can distribute");
        require(!p.frozen, "Project frozen");
        emit Payout(projectId, msg.value);
    }

    function claim() external nonReentrant {
        uint256 amount = claimable[msg.sender];
        require(amount > 0, "Nothing to claim");
        claimable[msg.sender] = 0;
        (bool success, ) = payable(msg.sender).call{value: amount}("");
        require(success, "Transfer failed");
    }

    function freeze(bytes32 projectId, bytes32 reasonHash) external {
        // require(isTgoSigner(msg.sender), "Not authorized"); // TGO Multi-Sig Check
        projects[projectId].frozen = true;
        emit Frozen(projectId, reasonHash);
    }
}
