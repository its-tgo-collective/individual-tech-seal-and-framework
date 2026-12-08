# The Physical Node Architecture: Beton & Aura

## 1. The Split: Stationary Guardian & Wearable Aura
The ITS ecosystem does not rely on a single device. It separates the physical infrastructure from the human identity.

*   **The Stationary Guardian (Beton-Knoten):** This is the heavy infrastructure. It is physically embedded in concrete or tamper-proof housings. It has no internet access by default, only a connection to the DNS-Mesh and the power grid (PLC). It holds the network routing capabilities but possesses **zero identity**. Without the Wearable Aura, it is dead hardware.
*   **The Wearable Aura:** This is the mobile identity of the user (e.g., a smartphone or a hardware token). It contains the PUF (Physical Unclonable Function) and the Biometric Fuzzy Extractor. 

## 2. The Interaction Principle
When the Wearable Aura comes into physical proximity (NFC/Bluetooth) of the Stationary Guardian, the hardware (Z6) verifies the cryptographic signature. 
*   Only then does the Guardian "wake up" and become an active part of the mesh.
*   If the Guardian is stolen or physically attacked (Tamper-mesh breach), it triggers Hard Zeroization. It becomes a useless brick because the attacker does not possess the Wearable Aura.

## 3. Emergency Fallback (Power Line Communication)
If the traditional internet fails, the Stationary Guardian can transmit emergency heartbeats or warnings via the power grid (PLC - Power Line Communication). It uses the physical power lines as a last-resort data carrier, ensuring the mesh stays alive even during total blackouts of standard telecom infrastructure.
