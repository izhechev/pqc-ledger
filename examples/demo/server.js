const { generateKeyPairSync } = require("node:crypto");
const keys = generateKeyPairSync("rsa", { modulusLength: 2048 });
