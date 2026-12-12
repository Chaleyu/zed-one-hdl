module top (
  input  logic       clk,
  input  logic       rst_n,
  output logic [7:0] count
);

  blink #(.WIDTH(8)) u_blink (
    .clk(clk),
    .rst_n(rst_n),
    .count(count)
  );

  always_ff @(posedge clk or negedge rst_n) begin
    if (!rst_n) count <= '0;
    else        count <= count + 1'b1;
  end

endmodule