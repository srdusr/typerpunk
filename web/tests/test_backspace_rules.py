"""Backspace rules on the typing screen.

Ctrl+Backspace is the word key: it always removes the trailing whitespace and
the word before it, so the caret lands before that word's first character
whatever state the typist is in. It used to do nothing at all once the space
after a correct word had been typed, which is the commonest state there is.
Plain Backspace keeps its own, different rule: the space that commits a word
is a wall, and it will not re-open a correct word behind it. See README.md to
run.
"""
from playwright.sync_api import sync_playwright
from helpers import FRONTEND_URL

def run():
    with sync_playwright() as p:
        b = p.chromium.launch()
        pg = b.new_context(viewport={"width":1280,"height":900}).new_page()
        errs=[]
        pg.on("pageerror", lambda e: errs.append(str(e)))
        pg.goto(FRONTEND_URL, timeout=40000)
        pg.evaluate("localStorage.clear(); localStorage.setItem('typerpunk:last_mode','words')")
        pg.reload(wait_until="networkidle"); pg.wait_for_timeout(700)
        pg.click('[data-action="pick-mode"]'); pg.wait_for_timeout(300)
        pg.click('.sp-popover .mode-popover-item[data-mode="words"]'); pg.wait_for_timeout(700)
        target = pg.evaluate("document.querySelector('.text-display').innerText")
        words = target.split()
        pg.locator(".typing-input").click()

        def typed():
            return pg.evaluate("document.querySelector('.typing-input').value")

        # Two correct words plus the space that commits the second one.
        pg.keyboard.type(words[0] + " " + words[1] + " ", delay=20)
        pg.wait_for_timeout(200)
        print("after typing:            ", repr(typed()))
        pg.keyboard.press("Control+Backspace"); pg.wait_for_timeout(250)
        after = typed()
        print("after ctrl+backspace:    ", repr(after))
        assert after == words[0] + " ", f"expected {words[0]!r} + space, got {after!r}"

        pg.keyboard.press("Control+Backspace"); pg.wait_for_timeout(250)
        print("after second ctrl+bksp:  ", repr(typed()))
        assert typed() == "", "second ctrl+backspace should clear the first word too"

        # Mid-word still deletes back to the word start.
        pg.keyboard.type(words[0] + " " + words[1][:3], delay=20)
        pg.wait_for_timeout(200)
        print("mid-word state:          ", repr(typed()))
        pg.keyboard.press("Control+Backspace"); pg.wait_for_timeout(250)
        print("after ctrl+backspace:    ", repr(typed()))
        assert typed() == words[0] + " ", "mid-word ctrl+backspace should stop at the word start"

        # Plain backspace still refuses to re-edit a committed correct word.
        pg.keyboard.type(words[1] + " ", delay=20); pg.wait_for_timeout(200)
        before = typed()
        pg.keyboard.press("Backspace"); pg.wait_for_timeout(250)
        print("plain backspace on committed word:", repr(before), "->", repr(typed()))
        assert typed() == before, "plain backspace must not re-open a committed correct word"

        print("page errors:", errs)
        print("test_backspace_rules: PASS")
        b.close()

if __name__ == "__main__":
    run()
