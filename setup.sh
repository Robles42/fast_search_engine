#!/bin/bash
echo "🛠️ Configurando entorno Nexora Search..."
mkdir -p my_docs
echo "Rust es potente." > my_docs/r.txt
echo "Fedora es Linux." > my_docs/f.txt
echo "Robles vive en Mazatlán." > my_docs/m.txt
echo "✅ Archivos de prueba creados."
echo "🚀 Ejecutando: cargo run"
cargo run
