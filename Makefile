REFFILE = /Users/michaelfritsch/Desktop/PDFfromXML/reference/Microsoft_Deutschland_GmbH_DE-TI2601959360.xml
OUTFILE = out.pdf

runtest: builddev
	cargo run -- $(REFFILE) $(OUTFILE)

builddev:
	cargo build
