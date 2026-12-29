from flask import Flask, render_template, jsonify, request
from cryptography.hazmat.primitives.asymmetric.x25519 import X25519PrivateKey, X25519PublicKey
from cryptography.hazmat.primitives.ciphers.aead import AESGCM
import os

app = Flask(__name__)

# ===== TOKENOMICS =====
MAX_SUPPLY = 10_000_000.0
INITIAL_REWARD = 5.0
HALVING_INTERVAL = 210_000
GENESIS_MSG = "Your money, your rules. No banks, no borders, no surveillance. The era of digital sovereignty is now. - MTA, 2026"

# ===== QUBITSHIELD WALLET =====
class Wallet:
    def __init__(self, name):
        self.name = name
        self.x25519_private = X25519PrivateKey.generate()
        self.x25519_public = self.x25519_private.public_key()
        self.address = self.x25519_public.public_bytes_raw().hex()[:40]

    def encrypt_amount(self, receiver_pub_bytes, amount):
        eph_private = X25519PrivateKey.generate()
        eph_public = eph_private.public_key()
        eph_pub_bytes = eph_public.public_bytes_raw()
        shared = eph_private.exchange(X25519PublicKey.from_public_bytes(receiver_pub_bytes))
        aesgcm = AESGCM(shared)
        nonce = os.urandom(12)
        ct = aesgcm.encrypt(nonce, str(amount).encode(), None)
        return nonce + ct, eph_pub_bytes

    def decrypt_amount(self, payload, eph_pub_bytes):
        shared = self.x25519_private.exchange(X25519PublicKey.from_public_bytes(eph_pub_bytes))
        aesgcm = AESGCM(shared)
        try:
            return aesgcm.decrypt(payload[:12], payload[12:], None).decode()
        except Exception:
            return "DECRYPTION FAILED"

mta_wallet = Wallet("MTA")
alice_wallet = Wallet("Alice")
last_tx = None
chain_length = 1
balance = 1000.0

# ===== ROUTES =====
@app.route('/')
def home():
    return render_template('index.html')

@app.route('/api/dashboard')
def dashboard():
    return jsonify({
        "mta_address": mta_wallet.address,
        "alice_address": alice_wallet.address,
        "balance": balance,
        "chain_length": chain_length,
        "reward": INITIAL_REWARD,
        "max_supply": MAX_SUPPLY,
        "halving_block": HALVING_INTERVAL,
        "genesis_msg": GENESIS_MSG
    })

@app.route('/api/send', methods=['POST'])
def send_encrypted():
    global last_tx, balance
    amount = float(request.get_json().get('amount', 0))
    if amount <= 0 or amount > balance:
        return jsonify({"error": "Invalid amount or insufficient balance"}), 400
    payload, eph_pub = mta_wallet.encrypt_amount(alice_wallet.x25519_public.public_bytes_raw(), amount)
    balance -= amount
    last_tx = {"amount_sent": amount, "encrypted_payload": payload.hex(),
               "ephemeral_pub": eph_pub.hex(), "sender": mta_wallet.address,
               "receiver": alice_wallet.address}
    return jsonify(last_tx)

@app.route('/api/mine')
def mine():
    global chain_length, balance
    chain_length += 1
    balance += INITIAL_REWARD
    return jsonify({"message": f"Block #{chain_length} mined!", "chain_length": chain_length,
                    "reward": INITIAL_REWARD, "balance": balance})

@app.route('/api/decrypt')
def decrypt():
    global last_tx
    if not last_tx:
        return jsonify({"error": "No transaction found. Send one first."}), 400
    payload = bytes.fromhex(last_tx["encrypted_payload"])
    eph_pub = bytes.fromhex(last_tx["ephemeral_pub"])
    decrypted = alice_wallet.decrypt_amount(payload, eph_pub)
    return jsonify({"encrypted_gibberish": last_tx["encrypted_payload"][:40] + "...",
                    "decrypted_amount": decrypted, "receiver": "Alice"})

if __name__ == '__main__':
    app.run(host='0.0.0.0', port=5000, debug=False)
