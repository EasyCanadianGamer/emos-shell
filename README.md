# EMOS-Shell

how to run

1. cargo build -Z build-std=core,alloc --target user.json
2. llvm-objcopy -O binary target/user/debug/EMOS-SHELL emos_shell.bin
3. cp emos_shell.bin ../emos/src/bin/ ( remember to delete the old shell binary)