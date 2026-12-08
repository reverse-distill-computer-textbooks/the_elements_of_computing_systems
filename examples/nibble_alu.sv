// Original four-bit ALU and exhaustive small testbench; not a Hack chip.
module nibble_alu(input wire [3:0] a, b, input wire sub,
                  output wire [3:0] result, output wire carry, overflow);
  wire [4:0] c;
  assign c[0] = sub;
  for (genvar i = 0; i < 4; i = i + 1) begin : digit
    wire bi, p;
    assign bi = b[i] ^ sub;
    assign p = a[i] ^ bi;
    assign result[i] = p ^ c[i];
    assign c[i+1] = (a[i] & bi) | (p & c[i]);
  end
  assign carry = c[4];
  assign overflow = c[3] ^ c[4];
endmodule

module tb;
  reg [3:0] a, b;
  reg sub;
  wire [3:0] result;
  wire carry, overflow;
  nibble_alu dut(a,b,sub,result,carry,overflow);
  integer aa, bb, ss, expected, signed_expected;
  initial begin
    for (aa=0;aa<16;aa=aa+1)
      for (bb=0;bb<16;bb=bb+1)
        for (ss=0;ss<2;ss=ss+1) begin
          a=aa[3:0]; b=bb[3:0]; sub=ss[0];
          expected = ss == 1 ? aa-bb : aa+bb;
          signed_expected = aa >= 8 ? aa-16 : aa;
          if (ss == 1) signed_expected = signed_expected - (bb >= 8 ? bb-16 : bb);
          else signed_expected = signed_expected + (bb >= 8 ? bb-16 : bb);
          #1;
          if (result !== expected[3:0] ||
              carry !== (ss == 1 ? expected >= 0 : expected >= 16) ||
              overflow !== (signed_expected < -8 || signed_expected > 7))
            $fatal(1,"Mismatch: a=%d b=%d sub=%d",aa,bb,ss);
        end
    $display("Verified 512 nibble ALU cases: result, carry and signed overflow.");
    $finish;
  end
endmodule
