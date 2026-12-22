import importlib.util
import struct
import tempfile
import unittest
from pathlib import Path

from PIL import Image

SCRIPT = Path(__file__).parents[1] / "tools" / "skin_to_voxels.py"
SPEC = importlib.util.spec_from_file_location("skin_to_voxels", SCRIPT)
assert SPEC and SPEC.loader
converter = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(converter)


class SkinVoxelConversionTests(unittest.TestCase):
    def test_output_header_and_records_are_compact_and_well_formed(self):
        with tempfile.TemporaryDirectory() as temporary:
            temporary = Path(temporary)
            skin = temporary / "skin.png"
            output = temporary / "voxels.bin"
            image = Image.new("RGBA", (64, 64), (0, 0, 0, 0))
            # Opaque pixels on the head-front base region.
            for y in range(8, 16):
                for x in range(8, 16):
                    image.putpixel((x, y), (210, 120, 80, 255))
            image.save(skin)

            count = converter.build(skin, output)
            data = output.read_bytes()

            self.assertEqual(data[:4], b"SDV1")
            self.assertEqual(struct.unpack("<I", data[4:8])[0], count)
            self.assertEqual(len(data), 8 + count * converter.RECORD.size)
            self.assertGreater(count, 0)

    def test_rejects_non_standard_dimensions(self):
        with tempfile.TemporaryDirectory() as temporary:
            skin = Path(temporary) / "bad.png"
            Image.new("RGBA", (32, 64), (0, 0, 0, 0)).save(skin)
            with self.assertRaises(SystemExit):
                converter.build(skin, Path(temporary) / "out.bin")


if __name__ == "__main__":
    unittest.main()
