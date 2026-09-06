"""Features that need no backend: the Obsidian vault importer, the Download
panel on the home page, the Suggestions typing aid, and the fact that no
advertising space is reserved while no ad network is wired. See README.md to
run.
"""
import os
import shutil
import tempfile

from playwright.sync_api import sync_playwright
from helpers import FRONTEND_URL


# A miniature Obsidian vault. `.obsidian` is what makes a folder a vault, and
# it and `.trash` both hold markdown that must never be offered as a note.
VAULT = {
    "Projects/alpha.md": (
        "---\ntags: [x]\n---\n\n# Alpha #tag\n\n"
        "Body text with [[Some Note|a link]] and ==a highlight==, long enough "
        "to make one real segment of typing practice.\n"
    ),
    "Daily/2026-09-01.md": (
        "# Monday\n\nA short daily entry with enough words in it to make one "
        "typeable segment of text.\n"
    ),
    ".obsidian/workspace.md": "# not a note\n\nshould never be listed\n",
    ".trash/deleted.md": "# deleted\n\nshould never be listed\n",
}


def build_vault(root):
    for path, body in VAULT.items():
        full = os.path.join(root, path)
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "w", encoding="utf-8") as handle:
            handle.write(body)


def run():
    vault_root = tempfile.mkdtemp(prefix="typerpunk_vault_")
    try:
        build_vault(os.path.join(vault_root, "vault"))
        with sync_playwright() as p:
            browser = p.chromium.launch()
            try:
                context = browser.new_context(
                    viewport={"width": 1280, "height": 900},
                    permissions=["clipboard-read", "clipboard-write"],
                )
                page = context.new_page()
                page.goto(FRONTEND_URL, timeout=40000)

                # No ad network is wired, so nothing may reserve space for one.
                assert page.locator(".ad-banner-top").count() == 0, "an ad banner was mounted"
                assert page.locator(".ad-rail").count() == 0, "an ad rail was mounted"
                banner_h = page.evaluate(
                    "getComputedStyle(document.documentElement)"
                    ".getPropertyValue('--ad-banner-h').trim()"
                )
                assert banner_h == "0px", f"header offset reserved for ads: {banner_h}"

                # Download: the panel opens and its copy button really copies.
                page.click('[data-action="open-download"]')
                page.wait_for_selector(".download-panel:not([hidden])", timeout=10000)
                names = page.locator(".download-item-name").all_inner_texts()
                assert len(names) >= 2, f"expected a download entry per client, got {names}"
                page.locator('[data-action="copy-command"]').first.click()
                page.wait_for_timeout(300)
                copied = page.evaluate("navigator.clipboard.readText()")
                assert copied.strip(), "copy button put nothing on the clipboard"
                page.click('[data-action="close-download"]')

                # Obsidian: pick the vault folder and load a note from it.
                page.evaluate("localStorage.setItem('typerpunk:last_mode','custom')")
                page.reload()
                page.wait_for_selector(".custom-panel:not([hidden])", timeout=10000)
                page.set_input_files(
                    ".custom-vault-input", os.path.join(vault_root, "vault")
                )
                page.wait_for_selector(".custom-vault:not([hidden])", timeout=10000)
                listed = page.locator(".custom-vault-note-name").all_inner_texts()
                assert "workspace" not in listed, ".obsidian content was offered as a note"
                assert "deleted" not in listed, ".trash content was offered as a note"
                assert set(listed) == {"2026-09-01", "alpha"}, f"unexpected note list: {listed}"

                page.fill(".custom-vault-filter", "alpha")
                page.wait_for_timeout(200)
                assert page.locator(".custom-vault-note").count() == 1, "filter did not narrow the list"
                page.locator(".custom-vault-note").first.click()
                page.wait_for_timeout(500)
                stored = page.evaluate(
                    "JSON.parse(localStorage.getItem('typerpunk:library') || '[]')"
                    ".map(d => d.name)"
                )
                assert "alpha" in stored, f"the note was not stored as a document: {stored}"

                # Suggestions: the bar names the word you are on, and the
                # marker moves with the caret.
                page.evaluate(
                    "localStorage.setItem('typerpunk:settings',"
                    " JSON.stringify({suggestions: true}));"
                    "localStorage.setItem('typerpunk:last_mode','words')"
                )
                page.reload()
                page.click('[data-action="pick-mode"]')
                page.wait_for_selector('.sp-popover .mode-popover-item[data-mode="words"]', timeout=10000)
                page.click('.sp-popover .mode-popover-item[data-mode="words"]')
                page.wait_for_selector(".suggestion-bar", timeout=10000)
                word = page.locator(".suggestion-bar").inner_text().strip()
                assert word, "the suggestion bar rendered no word"
                assert page.locator(".suggestion-done").count() == 0, \
                    "nothing is typed yet, so nothing should be dimmed"
                page.locator(".typing-input").click()
                # One character short of the word, so the caret is still
                # inside it and the bar is still showing this word. Typing the
                # whole of a short word would move it on to the next one.
                typed = max(1, len(word) - 1)
                page.keyboard.type(word[:typed], delay=40)
                page.wait_for_timeout(300)
                # The count of dimmed characters is the position of the
                # marker. Comparing the marker's own text instead looks
                # equivalent and is not: in a word like "that" the next
                # character is "t" both before and after, so a marker that
                # had moved correctly still read as unchanged.
                assert page.locator(".suggestion-done").count() == typed, \
                    "the next-character marker did not advance"
                assert page.locator(".suggestion-bar").inner_text().strip() == word, \
                    "the bar moved off the word before it was finished"

                print("test_custom_and_download: PASS")
            finally:
                browser.close()
    finally:
        shutil.rmtree(vault_root, ignore_errors=True)


if __name__ == "__main__":
    run()
