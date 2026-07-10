
    export async function connect_evm() {
        if (window.ethereum) {
            const accounts = await window.ethereum.request({ method: 'eth_requestAccounts' });
            return accounts[0];
        }
        throw new Error('MetaMask not found');
    }
    export async function connect_sol() {
        if (window.solana && window.solana.isPhantom) {
            const resp = await window.solana.connect();
            return resp.publicKey.toString();
        }
        throw new Error('Phantom wallet not found');
    }
