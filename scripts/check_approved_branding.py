"""Approved v2 Instant-Recognition PWDS Strike branding contract. Requires Pillow; does not modify files."""
from pathlib import Path
from hashlib import sha256
import json
import unittest
from PIL import Image
ROOT = Path(__file__).resolve().parents[1]
APP = 'SkinStrike'
APPROVED = '0ec3f8ee04c3631f76008956a9e0586052c3743228fede7aefde32f3fbe8bec6'
APPROVED_ICO = '87670bec1f132f5f94e4516a63683ae720aa79aa74428f0789689a01e522cab1'
class ApprovedBranding(unittest.TestCase):
    def test_exact_approved_source_and_readme(self):
        p = ROOT / 'assets/branding' / (APP + '.png')
        self.assertEqual(sha256(p.read_bytes()).hexdigest(), APPROVED)
        with Image.open(p) as image:
            rgba = image.convert('RGBA')
            self.assertEqual(rgba.size, (512,512))
            self.assertEqual(rgba.getpixel((0,0))[3], 0)
            self.assertEqual(rgba.getpixel((511,511))[3], 0)
        ico = ROOT / 'assets/branding' / (APP + '.ico')
        self.assertEqual(sha256(ico.read_bytes()).hexdigest(), APPROVED_ICO)
        docs_icon = ROOT/'docs/branding'/(APP+'.webp')
        self.assertEqual(sha256(docs_icon.read_bytes()).hexdigest(), 'adc050130dd3085cc77a1a313998f6225b86146351b11d0927fa403e2f1f6069')
        with Image.open(docs_icon) as image:
            self.assertEqual(image.format, 'WEBP')
            self.assertEqual(image.size, (512,512))
            image.load()
        self.assertIn('src="docs/branding/' + APP + '.webp"', (ROOT/'README.md').read_text(encoding="utf-8"))
        prov = json.loads((p.parent/'provenance.json').read_text(encoding="utf-8"))
        self.assertEqual(prov['sha256'], APPROVED)
        self.assertEqual(prov['ico_sha256'], APPROVED_ICO)
    def test_selected_foundation_pin_and_canonical_source(self):
        import subprocess
        contract = json.loads((ROOT/'foundation/candidate.json').read_text(encoding='utf-8'))
        self.assertEqual(contract['candidate_commit'], '9e0a9696f07dbc95666396b5353ed2f7a9d5cf5c')
        entry = subprocess.check_output(['git','ls-files','--stage','--','foundation/subcraft'],cwd=ROOT,text=True)
        self.assertEqual(entry.split()[:2], ['160000',contract['candidate_commit']])
        source = ROOT/'foundation/subcraft/assets/branding/SkinStrike.png'
        self.assertTrue(source.is_file(), 'initialize pinned foundation submodule')
        self.assertEqual(source.read_bytes(), (ROOT/'assets/branding/SkinStrike.png').read_bytes())
        ico_source = ROOT/'foundation/subcraft/assets/branding/SkinStrike.ico'
        self.assertEqual(ico_source.read_bytes(), (ROOT/'assets/branding/SkinStrike.ico').read_bytes())

if __name__ == "__main__":
    unittest.main()
