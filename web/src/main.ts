import { startApp } from './app.js';
import { loadLocalTexts } from './game.js';

const root = document.getElementById('root');
if (root) {
    loadLocalTexts().then(texts => startApp(root, texts));
}
