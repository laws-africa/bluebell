from pathlib import Path
from unittest import TestCase

from lxml import etree

from tests.support import ParserSupport


FIXTURES = Path(__file__).parent / 'fillin'
NS = 'http://docs.oasis-open.org/legaldocml/ns/akn/3.0'


class FillInTestCase(ParserSupport, TestCase):
    maxDiff = None

    def assert_xml_equal(self, expected, actual):
        self.assertEqual(etree.tostring(expected, method='c14n'), etree.tostring(actual, method='c14n'))

    def test_inline_tree_and_mixed_content(self):
        tree = self.parse('{{fillin.form{width 8em} **Name** tail {{fillin}}}}', 'line')
        field = tree.to_dict()['children'][0]
        self.assertEqual('inline', field['type'])
        self.assertEqual('fillIn', field['name'])
        self.assertEqual({'class': 'form', 'width': '8em'}, field['attribs'])
        self.assertEqual(['b', None, 'fillIn'], [child.get('name') for child in field['children']])
        self.assertEqual(' tail ', field['children'][1]['value'])
        self.assertEqual([], field['children'][2]['children'])

    def test_canonical_forms(self):
        cases = [
            ('{{fillin}}', '<fillIn/>', '{{fillin}}'),
            ('{{fillin{width 3em}}}', '<fillIn width="3em"/>', '{{fillin{width 3em}}}'),
            ('{{fillin Name}}', '<fillIn>Name</fillIn>', '{{fillin Name}}'),
            ('{{fillinName}}', '<fillIn>Name</fillIn>', '{{fillin Name}}'),
            ('{{fillin{width 8em} **Name**}}', '<fillIn width="8em"><b>Name</b></fillIn>',
             '{{fillin{width 8em} **Name**}}'),
            ('{{fillin }}', '<fillIn/>', '{{fillin}}'),
            ('{{fillin   }}', '<fillIn>  </fillIn>', '{{fillin   }}'),
            ('{{fillin  Name }}', '<fillIn> Name </fillIn>', '{{fillin  Name }}'),
            ('{{fillin{width }}}', '<fillIn width=""/>', '{{fillin{width }}}'),
        ]
        for source, field_xml, canonical in cases:
            with self.subTest(source=source):
                xml = self.parser.parse_to_xml(source, 'line')
                expected = etree.fromstring(f'<p xmlns="{NS}" eId="p_1">{field_xml}</p>')
                expected[0].set('eId', 'p_1__fillIn_1')
                self.assert_xml_equal(expected, xml)
                self.assertEqual(canonical + '\n\n', self.parser.unparse(xml))
                self.assert_xml_equal(xml, self.parser.parse_to_xml(self.parser.unparse(xml), 'line'))

    def test_shared_fixtures_roundtrip(self):
        for name in ['empty', 'mixed', 'literals', 'form']:
            with self.subTest(name=name):
                root = 'statement' if name == 'form' else 'line'
                xml = self.parser.parse_to_xml((FIXTURES / f'{name}.txt').read_text(), root)
                self.assert_xml_equal(xml, self.parser.parse_to_xml(self.parser.unparse(xml), root))
                fields = list(xml.iter(f'{{{NS}}}fillIn'))
                self.assertTrue(fields)
                if name == 'literals':
                    self.assertEqual(6, len(fields))
                    self.assertIn('{{FILLIN}}', xml.text)
                    self.assertIn('{{FILLIN Name}}', xml.text)
                    self.assertIn('{{fillIn Name}}', xml.text)
                    self.assertIn('{{FillIn}}', xml.text)
                    self.assertIn('{{fillin}}', xml.text)
                    self.assertEqual('literal {{fillin}} and **stars**', fields[0].text)
                    self.assertEqual(['Name', 'X', '_name', '-name', '123'],
                                     [field.text for field in fields[1:]])
                if name == 'mixed':
                    self.assertEqual('p_1__fillIn_1', fields[0].get('eId'))
                    self.assertEqual('form required', fields[0].get('class'))
                    self.assertEqual('calc(100% - 2ch)', fields[0].get('width'))
                    self.assertEqual('Before ', xml.text)
                    self.assertEqual(' tail ', fields[0].tail)

    def test_xml_unparse_parse_preserves_mixed_content_and_whitespace(self):
        xml = etree.fromstring((FIXTURES / 'mixed.xml').read_bytes())
        unparsed = self.parser.unparse(xml)
        self.assertIn('{{fillin{width 3em}}}', unparsed)
        self.assertIn('{{fillin   }}', unparsed)
        self.assertIn('{{fillin //Other//}}', unparsed)
        self.assertIn(r'\{\{fillin\}\}', unparsed)
        self.assert_xml_equal(xml, self.parser.parse_to_xml(unparsed, 'line'))

    def test_generic_empty_inline_spacing(self):
        for tag, attrs, marker in [
            ('abbr', '', 'abbr'), ('def', '', 'def'),
            ('term', '', 'term'), ('inline', ' name="em"', 'em'),
            ('ins', '', '+'), ('del', '', '-'), ('fillIn', '', 'fillin'),
        ]:
            for content, suffix in [('', ''), ('Name', ' Name'),
                                    ('  ', '   '), ('<b>Name</b>', ' **Name**')]:
                with self.subTest(tag=tag, content=content):
                    xml = etree.fromstring(
                        f'<p xmlns="{NS}"><{tag}{attrs}>{content}</{tag}></p>')
                    # The stylesheet already strips whitespace-only abbr nodes.
                    expected_suffix = '' if tag == 'abbr' and content == '  ' else suffix
                    self.assertEqual('{{' + marker + expected_suffix + '}}\n\n',
                                     self.parser.unparse(xml))
