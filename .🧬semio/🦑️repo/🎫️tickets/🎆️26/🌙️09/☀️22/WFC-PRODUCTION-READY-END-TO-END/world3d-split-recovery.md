# World3d split recovery

Restored the missing alpha helper from g1-m21 (SHA-256 `79abc60ab0ca17b6db754766396b215af85eca75663e7e1d3346dad0aff83f2f`) and replaced our unchanged earlier surface implementation with the peer version (SHA-256 `9a46b852e17c1b36a3e75710efd4be9df56d1ccc0c38aca6a60465949242bbb9`), which supplies the four newly extracted exports. The focused surface fixture passed and a direct alpha/exports check passed. No native build was started.
