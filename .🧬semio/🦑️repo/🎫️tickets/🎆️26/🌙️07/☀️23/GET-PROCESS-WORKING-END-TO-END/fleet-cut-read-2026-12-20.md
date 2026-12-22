# Fleet Cut Read

At 21:42 UTC read-only mesh observations on g1-m11 and g1-m01 returned the requested declaration SHA-256 438f0348c17812314940a365326215f6f37e4b044aa3cfd0f9f01ade1460935a but returned witness SHA-256 cb18b3a22db460a1b08f1e006f1bd4fc3ca6ab61a75b9e2d501e45683842cba7. g1-m15 returned the same declaration and witness SHA-256 0c482c8740dcdea3399547c17c0e3fa6f2c21827032e606a2b2e2a76805ec953. The current local witness is e87d83d8e25b25bf3845e091e8d916a8b48a5b3353c802d10b7fd67e1840384b. The three peers therefore did not hold both requested bytes at their read times. These partial reads do not attest a complete source cut or worker eligibility.

The m02 foreground was withdrawn while it waited for local tooling promotion and no answer was obtained. No job was dispatched. Full results are in runs 20261220T214216827Z-58958-ss3ooj, 20261220T214216838Z-58961-4rq2je and 20261220T214216851Z-58960-o5jgmy.
