"""Read/create a per-install random HMAC key. stdout is a private pipe to Rust."""
import os, sys, secrets, gi
gi.require_version('Secret','1')
from gi.repository import Secret
if sys.stdout.isatty() or len(sys.argv)!=2 or sys.argv[1]!='--pipe':
    sys.exit(1)
schema=Secret.Schema.new('com.k3guard.androidcleaner.identity',Secret.SchemaFlags.NONE,{'account':Secret.SchemaAttributeType.STRING})
attrs={'account':str(os.getuid())}
key=Secret.password_lookup_sync(schema,attrs,None)
if key is None:
    key=secrets.token_hex(32)
    if not Secret.password_store_sync(schema,attrs,Secret.COLLECTION_DEFAULT,'K3Guard Android Cleaner · Identitas lokal',key,None):sys.exit(2)
if len(key)!=64:sys.exit(3)
sys.stdout.write(key)
