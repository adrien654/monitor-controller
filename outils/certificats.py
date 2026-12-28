"""Crée src/certificats.bin à partir d'une liste d'autorités au format PEM (par exemple celle fournie avec Git).
Usage : python certificats.py ca-bundle.crt ../src/certificats.bin     (pip install cryptography)
Format attendu par WiFiClientSecure : nombre, puis pour chaque autorité longueur du nom, longueur de la clé, nom, clé."""
import re, struct, sys, warnings
from cryptography import x509
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat

warnings.simplefilter("ignore")
pem = open(sys.argv[1], "rb").read()
autorites = {}
for bloc in re.findall(rb"-----BEGIN CERTIFICATE-----.+?-----END CERTIFICATE-----", pem, re.S):
    c = x509.load_pem_x509_certificate(bloc)
    autorites[c.subject.public_bytes()] = c.public_key().public_bytes(Encoding.DER, PublicFormat.SubjectPublicKeyInfo)
sortie = struct.pack(">H", len(autorites))
for nom in sorted(autorites):                      # trié : la carte cherche par dichotomie
    cle = autorites[nom]
    sortie += struct.pack(">HH", len(nom), len(cle)) + nom + cle
open(sys.argv[2], "wb").write(sortie)
print(len(autorites), "autorités,", len(sortie), "octets")
