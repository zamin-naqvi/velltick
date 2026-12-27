"""Local browser integration test. Run from the workspace root."""
from pathlib import Path
import json
import sys
from playwright.sync_api import sync_playwright

with sync_playwright() as api:
    browser = api.chromium.launch(channel="msedge", headless=True)
    page = browser.new_page(viewport={"width":1280,"height":720})
    errors=[]
    page.on("pageerror",lambda exc: errors.append(str(exc)))
    page.goto(Path("playground/index.html").resolve().as_uri())
    assert page.locator("tbody tr").count()==5
    page.locator("#find").fill("Build")
    assert page.locator("tbody tr").count()==1
    page.locator("tbody tr").first.click()
    assert page.locator("aside").is_visible()
    page.locator("#peak").click()
    page.locator("#theme").click()
    page.locator("#zoom").click()
    page.locator("#metrics button").nth(1).click()
    page.locator("#graph canvas").click()
    page.locator("#file").set_input_files({"name":"bad.json","mimeType":"application/json","buffer":b"{}"})
    page.wait_for_function("document.querySelector('#source').textContent.includes('Invalid')")
    replay=Path(sys.argv[1]).read_bytes() if len(sys.argv)>1 else json.dumps({"velltick":1,"samples":[{"t":0,"cpu":30,"ram":40,"disk":None,"gpu":None,"up":0,"down":0,"rows":[[1,3,4000,None,None,False,True]]}]}).encode()
    page.locator("#file").set_input_files({"name":"good.json","mimeType":"application/json","buffer":replay})
    page.wait_for_function("document.querySelector('#source').textContent.includes('Local recording')")
    assert page.locator("tbody tr").count()>0
    page.locator("tbody tr").first.click()
    assert page.locator("#name").inner_text().startswith("Process ")
    print(page.locator("#source").inner_text())
    assert not errors,errors
    browser.close()
